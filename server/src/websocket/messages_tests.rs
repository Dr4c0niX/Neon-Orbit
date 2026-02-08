use uuid::Uuid;
use chrono::Utc;
use serde_json;

use crate::websocket::messages::*;
use crate::models::message::Message;
use mongodb::bson::oid::ObjectId;

#[cfg(test)]
mod serialization_tests {
    use super::*;

    #[test]
    fn test_client_message_authenticate() {
        let json = r#"{"type":"authenticate","token":"abc123"}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        match msg {
            ClientMessage::Authenticate { token } => assert_eq!(token, "abc123"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_join_channel() {
        let id = Uuid::new_v4();
        let json = format!(r#"{{"type":"join_channel","channel_id":"{}"}}"#, id);
        let msg: ClientMessage = serde_json::from_str(&json).unwrap();
        match msg {
            ClientMessage::JoinChannel { channel_id } => assert_eq!(channel_id, id),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_leave_channel() {
        let id = Uuid::new_v4();
        let json = format!(r#"{{"type":"leave_channel","channel_id":"{}"}}"#, id);
        let msg: ClientMessage = serde_json::from_str(&json).unwrap();
        match msg {
            ClientMessage::LeaveChannel { channel_id } => assert_eq!(channel_id, id),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_send_message() {
        let id = Uuid::new_v4();
        let json = format!(r#"{{"type":"send_message","channel_id":"{}","content":"hello"}}"#, id);
        let msg: ClientMessage = serde_json::from_str(&json).unwrap();
        match msg {
            ClientMessage::SendMessage { channel_id, content, attachment_urls } => {
                assert_eq!(channel_id, id);
                assert_eq!(content, "hello");
                assert!(attachment_urls.is_none());
            },
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_send_message_with_attachments() {
        let id = Uuid::new_v4();
        let json = format!(r#"{{"type":"send_message","channel_id":"{}","content":"hi","attachment_urls":["file1.png"]}}"#, id);
        let msg: ClientMessage = serde_json::from_str(&json).unwrap();
        match msg {
            ClientMessage::SendMessage { attachment_urls, .. } => {
                assert_eq!(attachment_urls.unwrap(), vec!["file1.png"]);
            },
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_edit_message() {
        let json = r#"{"type":"edit_message","message_id":"abc","content":"edited"}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        match msg {
            ClientMessage::EditMessage { message_id, content } => {
                assert_eq!(message_id, "abc");
                assert_eq!(content, "edited");
            },
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_delete_message() {
        let json = r#"{"type":"delete_message","message_id":"xyz"}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        match msg {
            ClientMessage::DeleteMessage { message_id } => assert_eq!(message_id, "xyz"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_start_typing() {
        let id = Uuid::new_v4();
        let json = format!(r#"{{"type":"start_typing","channel_id":"{}"}}"#, id);
        let msg: ClientMessage = serde_json::from_str(&json).unwrap();
        match msg {
            ClientMessage::StartTyping { channel_id } => assert_eq!(channel_id, id),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_stop_typing() {
        let id = Uuid::new_v4();
        let json = format!(r#"{{"type":"stop_typing","channel_id":"{}"}}"#, id);
        let msg: ClientMessage = serde_json::from_str(&json).unwrap();
        match msg {
            ClientMessage::StopTyping { channel_id } => assert_eq!(channel_id, id),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn test_client_message_ping() {
        let json = r#"{"type":"ping"}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        assert!(matches!(msg, ClientMessage::Ping));
    }

    #[test]
    fn test_server_message_authenticated_serialize() {
        let uid = Uuid::new_v4();
        let msg = ServerMessage::Authenticated { user_id: uid, username: "test".into() };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("authenticated"));
        assert!(json.contains(&uid.to_string()));
    }

    #[test]
    fn test_server_message_auth_error_serialize() {
        let msg = ServerMessage::AuthError { reason: "bad token".into() };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("auth_error"));
        assert!(json.contains("bad token"));
    }

    #[test]
    fn test_server_message_new_message_serialize() {
        let dto = MessageDto {
            id: "abc".into(),
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "user".into(),
            content: "hello".into(),
            attachment_urls: vec![],
            created_at: Utc::now(),
            updated_at: None,
        };
        let msg = ServerMessage::NewMessage { message: dto };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("new_message"));
        assert!(json.contains("hello"));
    }

    #[test]
    fn test_server_message_message_deleted_serialize() {
        let cid = Uuid::new_v4();
        let msg = ServerMessage::MessageDeleted { channel_id: cid, message_id: "del123".into() };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("message_deleted"));
        assert!(json.contains("del123"));
    }

    #[test]
    fn test_server_message_pong_serialize() {
        let msg = ServerMessage::Pong;
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("pong"));
    }

    #[test]
    fn test_server_message_error_helper() {
        let msg = ServerMessage::error(ErrorCode::NotAuthenticated, "please login");
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("error"));
        assert!(json.contains("not_authenticated"));
        assert!(json.contains("please login"));
    }

    #[test]
    fn test_server_message_user_online_serialize() {
        let sid = Uuid::new_v4();
        let uid = Uuid::new_v4();
        let msg = ServerMessage::UserOnline { server_id: sid, user_id: uid, username: "bob".into() };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("user_online"));
        assert!(json.contains("bob"));
    }

    #[test]
    fn test_server_message_user_offline_serialize() {
        let sid = Uuid::new_v4();
        let uid = Uuid::new_v4();
        let msg = ServerMessage::UserOffline { server_id: sid, user_id: uid };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("user_offline"));
    }

    #[test]
    fn test_server_message_presence_list_serialize() {
        let sid = Uuid::new_v4();
        let users = vec![
            OnlineUser { user_id: Uuid::new_v4(), username: "alice".into() },
            OnlineUser { user_id: Uuid::new_v4(), username: "bob".into() },
        ];
        let msg = ServerMessage::PresenceList { server_id: sid, users };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("presence_list"));
        assert!(json.contains("alice"));
        assert!(json.contains("bob"));
    }

    #[test]
    fn test_server_message_user_typing_serialize() {
        let cid = Uuid::new_v4();
        let uid = Uuid::new_v4();
        let msg = ServerMessage::UserTyping { channel_id: cid, user_id: uid, username: "typ".into() };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("user_typing"));
    }

    #[test]
    fn test_server_message_user_stopped_typing_serialize() {
        let cid = Uuid::new_v4();
        let uid = Uuid::new_v4();
        let msg = ServerMessage::UserStoppedTyping { channel_id: cid, user_id: uid };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("user_stopped_typing"));
    }

    #[test]
    fn test_server_message_joined_channel_serialize() {
        let cid = Uuid::new_v4();
        let msg = ServerMessage::JoinedChannel { channel_id: cid };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("joined_channel"));
    }

    #[test]
    fn test_server_message_left_channel_serialize() {
        let cid = Uuid::new_v4();
        let msg = ServerMessage::LeftChannel { channel_id: cid };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("left_channel"));
    }

    #[test]
    fn test_server_message_message_updated_serialize() {
        let dto = MessageDto {
            id: "upd".into(),
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "user".into(),
            content: "updated content".into(),
            attachment_urls: vec!["file.png".into()],
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
        };
        let msg = ServerMessage::MessageUpdated { message: dto };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("message_updated"));
        assert!(json.contains("updated content"));
        assert!(json.contains("updated_at"));
    }

    #[test]
    fn test_message_dto_from_message() {
        let oid = ObjectId::new();
        let msg = Message {
            id: Some(oid),
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "fromtest".into(),
            content: "content".into(),
            attachment_urls: vec!["a.png".into()],
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
        };
        let dto = MessageDto::from_message(msg.clone());
        assert_eq!(dto.id, oid.to_hex());
        assert_eq!(dto.username, "fromtest");
        assert_eq!(dto.content, "content");
        assert_eq!(dto.attachment_urls, vec!["a.png"]);
        assert!(dto.updated_at.is_some());
    }

    #[test]
    fn test_message_dto_from_message_no_id() {
        let msg = Message {
            id: None,
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "test".into(),
            content: "content".into(),
            attachment_urls: vec![],
            created_at: Utc::now(),
            updated_at: None,
        };
        let dto = MessageDto::from_message(msg);
        assert_eq!(dto.id, "");
        assert!(dto.updated_at.is_none());
    }

    #[test]
    fn test_error_code_all_variants_serialize() {
        let codes = vec![
            ErrorCode::NotAuthenticated,
            ErrorCode::InvalidToken,
            ErrorCode::NotMember,
            ErrorCode::NotAuthorized,
            ErrorCode::ChannelNotFound,
            ErrorCode::ServerNotFound,
            ErrorCode::MessageNotFound,
            ErrorCode::InvalidMessage,
            ErrorCode::InternalError,
        ];
        for code in codes {
            let msg = ServerMessage::error(code.clone(), "test");
            let json = serde_json::to_string(&msg).unwrap();
            assert!(json.contains("error"));
            let deserialized: ServerMessage = serde_json::from_str(&json).unwrap();
            match deserialized {
                ServerMessage::Error { code: c, .. } => assert_eq!(c, code),
                _ => panic!("wrong variant"),
            }
        }
    }

    #[test]
    fn test_message_error_display() {
        use crate::services::message_service::MessageError;

        let errors = vec![
            (MessageError::NotAuthenticated, "Not authenticated"),
            (MessageError::NotMember, "Not a member of this server"),
            (MessageError::NotAuthorized, "Not authorized to perform this action"),
            (MessageError::ChannelNotFound, "Channel not found"),
            (MessageError::MessageNotFound, "Message not found"),
            (MessageError::DatabaseError("oops".into()), "Database error: oops"),
        ];

        for (err, expected) in errors {
            assert_eq!(format!("{}", err), expected);
        }
    }
}
