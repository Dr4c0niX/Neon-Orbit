use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;

use crate::models::channel::{Channel, NewChannel, UpdateChannel};
use crate::models::member::Member;
use crate::repositories::traits::{ChannelRepository, MemberRepository, DbError};
use crate::services::channel_services::ChannelServiceImpl;
use crate::services::traits::{
    ChannelService, ChannelError,
    CreateChannelRequest, UpdateChannelRequest
};

// Constantes de rôles
const ROLE_MEMBER: i32 = 0;
const ROLE_ADMIN: i32 = 1;
const ROLE_OWNER: i32 = 2;
struct MockChannelRepository {
    channels: HashMap<Uuid, Channel>,
    should_fail: bool,
}

impl MockChannelRepository {
    fn new() -> Self {
        Self {
            channels: HashMap::new(),
            should_fail: false,
        }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
    }

    fn add_channel(&mut self, channel: Channel) {
        self.channels.insert(channel.id, channel);
    }
}

impl ChannelRepository for MockChannelRepository {
    fn create(&mut self, new_channel: NewChannel) -> Result<Channel, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id: new_channel.server_id,
            name: new_channel.name,
        };

        self.channels.insert(channel.id, channel.clone());
        Ok(channel)
    }

    fn find_by_id(&mut self, channel_id: Uuid) -> Result<Option<Channel>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.channels.get(&channel_id).cloned())
    }

    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Channel>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.channels
            .values()
            .filter(|c| c.server_id == server_id)
            .cloned()
            .collect())
    }

    fn update(&mut self, channel_id: Uuid, changes: UpdateChannel) -> Result<Channel, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let channel = self.channels
            .get_mut(&channel_id)
            .ok_or(DbError::NotFound)?;

        if let Some(name) = changes.name {
            channel.name = name;
        }

        Ok(channel.clone())
    }

    fn delete(&mut self, channel_id: Uuid) -> Result<bool, DbError> {
        if self.should_fail {
            return Err(DbError::DeleteError("Simulated DB error".to_string()));
        }
        Ok(self.channels.remove(&channel_id).is_some())
    }
}
struct MockMemberRepository {
    members: HashMap<(Uuid, Uuid), Member>, // (server_id, user_id) -> Member
    should_fail: bool,
}

impl MockMemberRepository {
    fn new() -> Self {
        Self {
            members: HashMap::new(),
            should_fail: false,
        }
    }

    fn add_member(&mut self, member: Member) {
        self.members.insert((member.server_id, member.user_id), member);
    }
}

impl MemberRepository for MockMemberRepository {
    fn create(&mut self, new_member: crate::models::member::NewMember) -> Result<Member, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let member = Member {
            server_id: new_member.server_id,
            user_id: new_member.user_id,
            role: new_member.role,
            joined_date: new_member.joined_date,
        };

        self.members.insert((member.server_id, member.user_id), member.clone());
        Ok(member)
    }

    fn find_by_server_and_user(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Option<Member>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.members.get(&(server_id, user_id)).cloned())
    }

    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Member>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.members
            .values()
            .filter(|m| m.server_id == server_id)
            .cloned()
            .collect())
    }

    fn find_servers_by_user(&mut self, user_id: Uuid) -> Result<Vec<Uuid>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.members
            .values()
            .filter(|m| m.user_id == user_id)
            .map(|m| m.server_id)
            .collect())
    }

    fn update_role(&mut self, server_id: Uuid, user_id: Uuid, changes: crate::models::member::UpdateMember) -> Result<Member, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let member = self.members
            .get_mut(&(server_id, user_id))
            .ok_or(DbError::NotFound)?;

        if let Some(role) = changes.role {
            member.role = role;
        }

        Ok(member.clone())
    }

    fn delete(&mut self, server_id: Uuid, user_id: Uuid) -> Result<bool, DbError> {
        if self.should_fail {
            return Err(DbError::DeleteError("Simulated DB error".to_string()));
        }
        Ok(self.members.remove(&(server_id, user_id)).is_some())
    }
}
#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_create_channel_as_owner() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: ROLE_OWNER,
            joined_date: Utc::now(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = CreateChannelRequest {
            name: "general".to_string(),
        };

        let result = service.create_channel(owner_id, server_id, request);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "general");
        assert_eq!(channel.server_id, server_id);
    }

    #[test]
    fn test_create_channel_as_admin() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin_id,
            role: ROLE_ADMIN,
            joined_date: Utc::now(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = CreateChannelRequest {
            name: "announcements".to_string(),
        };

        let result = service.create_channel(admin_id, server_id, request);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "announcements");
    }

    #[test]
    fn test_list_server_channels_as_member() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "general".to_string(),
        });
        channel_repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "random".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.list_server_channels(user_id, server_id);

        assert!(result.is_ok());
        let channels = result.unwrap();
        assert_eq!(channels.len(), 2);
    }

    #[test]
    fn test_get_channel_as_member() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "general".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.get_channel(user_id, channel_id);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.id, channel_id);
    }

    #[test]
    fn test_update_channel_as_owner() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: ROLE_OWNER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "old-name".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = UpdateChannelRequest {
            name: Some("new-name".to_string()),
        };

        let result = service.update_channel(owner_id, channel_id, request);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "new-name");
    }

    #[test]
    fn test_update_channel_as_admin() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin_id,
            role: ROLE_ADMIN,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "old-name".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = UpdateChannelRequest {
            name: Some("new-name".to_string()),
        };

        let result = service.update_channel(admin_id, channel_id, request);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "new-name");
    }

    #[test]
    fn test_delete_channel_as_owner() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: ROLE_OWNER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "to-delete".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.delete_channel(owner_id, channel_id);

        assert!(result.is_ok());
    }

    #[test]
    fn test_delete_channel_as_admin() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin_id,
            role: ROLE_ADMIN,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "to-delete".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.delete_channel(admin_id, channel_id);

        assert!(result.is_ok());
    }
}
#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_create_channel_as_member_unauthorized() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let member_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: member_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = CreateChannelRequest {
            name: "general".to_string(),
        };

        let result = service.create_channel(member_id, server_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::Unauthorized));
    }

    #[test]
    fn test_create_channel_not_member() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = CreateChannelRequest {
            name: "general".to_string(),
        };

        let result = service.create_channel(user_id, server_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::Unauthorized));
    }

    #[test]
    fn test_list_server_channels_not_member() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.list_server_channels(user_id, server_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::Unauthorized));
    }

    #[test]
    fn test_get_channel_not_found() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.get_channel(user_id, channel_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::NotFound));
    }

    #[test]
    fn test_get_channel_not_member() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "general".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.get_channel(user_id, channel_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::Unauthorized));
    }

    #[test]
    fn test_update_channel_as_member_unauthorized() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let member_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: member_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "general".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = UpdateChannelRequest {
            name: Some("new-name".to_string()),
        };

        let result = service.update_channel(member_id, channel_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::Unauthorized));
    }

    #[test]
    fn test_update_channel_not_found() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = UpdateChannelRequest {
            name: Some("new-name".to_string()),
        };

        let result = service.update_channel(owner_id, channel_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::NotFound));
    }

    #[test]
    fn test_delete_channel_as_member_unauthorized() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let member_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: member_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "general".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.delete_channel(member_id, channel_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::Unauthorized));
    }

    #[test]
    fn test_delete_channel_not_found() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.delete_channel(owner_id, channel_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::NotFound));
    }

    #[test]
    fn test_create_channel_db_error() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: ROLE_OWNER,
            joined_date: Utc::now(),
        });

        channel_repo.simulate_failure();

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = CreateChannelRequest {
            name: "general".to_string(),
        };

        let result = service.create_channel(owner_id, server_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ChannelError::DatabaseError(_)));
    }
}
#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_list_server_channels_empty() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.list_server_channels(user_id, server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_update_channel_partial() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();
        let channel_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: ROLE_OWNER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: channel_id,
            server_id,
            name: "old-name".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let request = UpdateChannelRequest {
            name: None,
        };

        let result = service.update_channel(owner_id, channel_id, request);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "old-name");
    }

    #[test]
    fn test_list_channels_multiple_servers() {
        let mut channel_repo = MockChannelRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server1_id = Uuid::new_v4();
        let server2_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id: server1_id,
            user_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        });

        channel_repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id: server1_id,
            name: "general".to_string(),
        });
        channel_repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id: server2_id,
            name: "other-server-channel".to_string(),
        });

        let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);
        let result = service.list_server_channels(user_id, server1_id);

        assert!(result.is_ok());
        let channels = result.unwrap();
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].name, "general");
    }
}