use uuid::Uuid;
use chrono::Utc;
use std::sync::{Arc, Mutex};
use std::pin::Pin;
use std::future::Future;
use mongodb::bson::oid::ObjectId;

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::models::channel::Channel;
use crate::models::member::Member;
use crate::repositories::traits::{MessageRepository, ChannelRepository, MemberRepository, DbError};
use crate::services::message_service::{MessageService, MessageError};
use crate::services::server_services::{ROLE_OWNER};

struct MockMessageRepo {
    messages: Arc<Mutex<Vec<Message>>>,
}

impl MessageRepository for MockMessageRepo {
    fn save_message(&self, msg: NewMessage) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        let message = Message {
            id: Some(ObjectId::new()),
            channel_id: msg.channel_id,
            server_id: msg.server_id,
            user_id: msg.user_id,
            username: msg.username,
            content: msg.content,
            attachment_urls: msg.attachment_urls,
            created_at: Utc::now(),
            updated_at: None,
        };
        self.messages.lock().unwrap().push(message.clone());
        Box::pin(async move { Ok(message) })
    }

    fn find_by_id(&self, id: &str) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let id = id.to_string();
        let msgs = self.messages.lock().unwrap().clone();
        Box::pin(async move {
            Ok(msgs.iter().find(|m| m.id.as_ref().map(|oid| oid.to_hex()) == Some(id.clone())).cloned())
        })
    }

    fn find_by_channel(&self, _c: Uuid, _l: i64, _b: Option<chrono::DateTime<Utc>>) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> {
        let msgs = self.messages.lock().unwrap().clone();
        Box::pin(async move { Ok(msgs) })
    }

    fn update_message(&self, id: &str, changes: UpdateMessage) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let id = id.to_string();
        let mut msgs = self.messages.lock().unwrap();
        let res = msgs.iter_mut().find(|m| m.id.as_ref().map(|o| o.to_hex()) == Some(id.clone())).map(|m| {
            if let Some(content) = changes.content {
                m.content = content;
            }
            m.clone()
        });
        Box::pin(async move { Ok(res) })
    }

    fn delete_message(&self, _id: &str) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        Box::pin(async move { Ok(true) })
    }

    fn delete_by_channel(&self, _c: Uuid) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> {
        Box::pin(async move { Ok(1) })
    }
}

struct MockChannelRepo { pub channel: Option<Channel>, pub should_fail: bool }
impl ChannelRepository for MockChannelRepo {
    fn find_by_id(&mut self, _id: Uuid) -> Result<Option<Channel>, DbError> {
        if self.should_fail { return Err(DbError::ConnectionError("fail".into())); }
        Ok(self.channel.clone())
    }
    fn create(&mut self, _: crate::models::channel::NewChannel) -> Result<Channel, DbError> { unreachable!() }
    fn find_by_server(&mut self, _: Uuid) -> Result<Vec<Channel>, DbError> { unreachable!() }
    fn update(&mut self, _: Uuid, _: crate::models::channel::UpdateChannel) -> Result<Channel, DbError> { unreachable!() }
    fn delete(&mut self, _: Uuid) -> Result<bool, DbError> { unreachable!() }
}

struct MockMemberRepo { pub member: Option<Member>, pub should_fail: bool }
impl MemberRepository for MockMemberRepo {
    fn find_by_server_and_user(&mut self, _s: Uuid, _u: Uuid) -> Result<Option<Member>, DbError> {
        if self.should_fail { return Err(DbError::ConnectionError("fail".into())); }
        Ok(self.member.clone())
    }
    fn create(&mut self, _: crate::models::member::NewMember) -> Result<Member, DbError> { unreachable!() }
    fn find_by_server(&mut self, _: Uuid) -> Result<Vec<Member>, DbError> { unreachable!() }
    fn find_servers_by_user(&mut self, _: Uuid) -> Result<Vec<Uuid>, DbError> { unreachable!() }
    fn update_role(&mut self, _: Uuid, _: Uuid, _: crate::models::member::UpdateMember) -> Result<Member, DbError> { unreachable!() }
    fn delete(&mut self, _: Uuid, _: Uuid) -> Result<bool, DbError> { unreachable!() }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;

    #[tokio::test]
    async fn test_nominal_flow() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let fake_member = Member { server_id: sid, user_id: uid, role: ROLE_OWNER, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };
        
        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);

        let res = service.create_message(uid, "tester".into(), cid, "hello".into(), vec![]).await;
        assert!(res.is_ok());
        let msg_id = res.unwrap().id.unwrap().to_hex();

        assert!(service.get_channel_history(uid, cid, 10, None).await.is_ok());

        assert!(service.update_message(uid, &msg_id, "new content".into()).await.is_ok());

        assert!(service.delete_message(uid, &msg_id).await.is_ok());
    }

    #[tokio::test]
    async fn test_error_branches() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        
        let mut c_repo = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo = MockMemberRepo { member: None, should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };
        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let res = service.create_message(uid, "u".into(), cid, "h".into(), vec![]).await;
        assert!(matches!(res.unwrap_err(), MessageError::ChannelNotFound));

        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };
        let mut c_repo_2 = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo_2 = MockMemberRepo { member: None, should_fail: false };
        let mut service_2 = MessageService::new(&msg_repo, &mut c_repo_2, &mut m_repo_2);
        let res_2 = service_2.create_message(uid, "u".into(), cid, "h".into(), vec![]).await;
        assert!(matches!(res_2.unwrap_err(), MessageError::NotMember));
    }

    #[tokio::test]
    async fn test_db_failure_branch() {
        let mut c_repo = MockChannelRepo { channel: None, should_fail: true };
        let mut m_repo = MockMemberRepo { member: None, should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };
        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);

        let res = service.get_channel_history(Uuid::new_v4(), Uuid::new_v4(), 10, None).await;
        assert!(matches!(res.unwrap_err(), MessageError::DatabaseError(_)));
    }

    #[tokio::test]
    async fn test_get_message_success() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let fake_member = Member { server_id: sid, user_id: uid, role: ROLE_OWNER, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let created = service.create_message(uid, "tester".into(), cid, "hello".into(), vec![]).await.unwrap();
        let msg_id = created.id.unwrap().to_hex();

        let res = service.get_message(uid, &msg_id).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap().content, "hello");
    }

    #[tokio::test]
    async fn test_get_message_not_found() {
        let uid = Uuid::new_v4();
        let mut c_repo = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo = MockMemberRepo { member: None, should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let res = service.get_message(uid, "000000000000000000000000").await;
        assert!(matches!(res.unwrap_err(), MessageError::MessageNotFound));
    }

    #[tokio::test]
    async fn test_get_message_not_member() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let other_uid = Uuid::new_v4();
        let fake_member = Member { server_id: sid, user_id: uid, role: ROLE_OWNER, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let created = service.create_message(uid, "tester".into(), cid, "hello".into(), vec![]).await.unwrap();
        let msg_id = created.id.unwrap().to_hex();

        let mut c_repo2 = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo2 = MockMemberRepo { member: None, should_fail: false };
        let mut service2 = MessageService::new(&msg_repo, &mut c_repo2, &mut m_repo2);
        let res = service2.get_message(other_uid, &msg_id).await;
        assert!(matches!(res.unwrap_err(), MessageError::NotMember));
    }

    #[tokio::test]
    async fn test_update_message_not_authorized() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let other_uid = Uuid::new_v4();
        let fake_member = Member { server_id: sid, user_id: uid, role: ROLE_OWNER, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let created = service.create_message(uid, "tester".into(), cid, "hello".into(), vec![]).await.unwrap();
        let msg_id = created.id.unwrap().to_hex();

        let res = service.update_message(other_uid, &msg_id, "hacked".into()).await;
        assert!(matches!(res.unwrap_err(), MessageError::NotAuthorized));
    }

    #[tokio::test]
    async fn test_update_message_not_found() {
        let uid = Uuid::new_v4();
        let mut c_repo = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo = MockMemberRepo { member: None, should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let res = service.update_message(uid, "000000000000000000000000", "new".into()).await;
        assert!(matches!(res.unwrap_err(), MessageError::MessageNotFound));
    }

    #[tokio::test]
    async fn test_delete_message_not_found() {
        let uid = Uuid::new_v4();
        let mut c_repo = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo = MockMemberRepo { member: None, should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let res = service.delete_message(uid, "000000000000000000000000").await;
        assert!(matches!(res.unwrap_err(), MessageError::MessageNotFound));
    }

    #[tokio::test]
    async fn test_delete_message_by_admin() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let admin_uid = Uuid::new_v4();
        let fake_member = Member { server_id: sid, user_id: uid, role: 0, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let created = service.create_message(uid, "user".into(), cid, "to delete".into(), vec![]).await.unwrap();
        let msg_id = created.id.unwrap().to_hex();

        let admin_member = Member { server_id: sid, user_id: admin_uid, role: crate::services::server_services::ROLE_ADMIN, joined_date: Utc::now() };
        let mut c_repo2 = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo2 = MockMemberRepo { member: Some(admin_member), should_fail: false };
        let mut service2 = MessageService::new(&msg_repo, &mut c_repo2, &mut m_repo2);

        let res = service2.delete_message(admin_uid, &msg_id).await;
        assert!(res.is_ok());
    }

    #[tokio::test]
    async fn test_delete_message_unauthorized_member() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let other_uid = Uuid::new_v4();
        let fake_member = Member { server_id: sid, user_id: uid, role: 0, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let created = service.create_message(uid, "user".into(), cid, "msg".into(), vec![]).await.unwrap();
        let msg_id = created.id.unwrap().to_hex();

        let other_member = Member { server_id: sid, user_id: other_uid, role: 0, joined_date: Utc::now() };
        let mut c_repo2 = MockChannelRepo { channel: None, should_fail: false };
        let mut m_repo2 = MockMemberRepo { member: Some(other_member), should_fail: false };
        let mut service2 = MessageService::new(&msg_repo, &mut c_repo2, &mut m_repo2);

        let res = service2.delete_message(other_uid, &msg_id).await;
        assert!(matches!(res.unwrap_err(), MessageError::NotAuthorized));
    }

    #[tokio::test]
    async fn test_create_message_with_attachments() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let fake_member = Member { server_id: sid, user_id: uid, role: 0, joined_date: Utc::now() };
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: Some(fake_member), should_fail: false };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let attachments = vec!["https://example.com/file.png".to_string()];
        let res = service.create_message(uid, "tester".into(), cid, "with file".into(), attachments.clone()).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap().attachment_urls, attachments);
    }

    #[tokio::test]
    async fn test_member_repo_failure() {
        let (sid, uid, cid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let fake_channel = Channel { id: cid, server_id: sid, name: "test".into() };

        let mut c_repo = MockChannelRepo { channel: Some(fake_channel), should_fail: false };
        let mut m_repo = MockMemberRepo { member: None, should_fail: true };
        let msg_repo = MockMessageRepo { messages: Arc::new(Mutex::new(vec![])) };

        let mut service = MessageService::new(&msg_repo, &mut c_repo, &mut m_repo);
        let res = service.create_message(uid, "u".into(), cid, "h".into(), vec![]).await;
        assert!(matches!(res.unwrap_err(), MessageError::DatabaseError(_)));
    }
}