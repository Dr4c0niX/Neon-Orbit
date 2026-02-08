use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;

use crate::models::server::{Server, NewServer, UpdateServer};
use crate::models::member::{Member, NewMember, UpdateMember};
use crate::repositories::traits::{ServerRepository, MemberRepository, DbError};
use crate::services::server_services::ServerServiceImpl;
use crate::services::traits::{
    ServerService, ServerError,
    CreateServerRequest, UpdateServerRequest, UpdateMemberRoleRequest
};


struct MockServerRepository {
    servers: HashMap<Uuid, Server>,
    should_fail: bool,
}

impl MockServerRepository {
    fn new() -> Self {
        Self {
            servers: HashMap::new(),
            should_fail: false,
        }
    }

    fn add_server(&mut self, server: Server) {
        self.servers.insert(server.id, server);
    }
}

impl ServerRepository for MockServerRepository {
    fn create(&mut self, new_server: NewServer) -> Result<Server, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let server = Server {
            id: Uuid::new_v4(),
            name: new_server.name,
            icon_url: new_server.icon_url,
            owner_id: new_server.owner_id,
        };

        self.servers.insert(server.id, server.clone());
        Ok(server)
    }

    fn find_by_id(&mut self, server_id: Uuid) -> Result<Option<Server>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.servers.get(&server_id).cloned())
    }

    fn find_by_user(&mut self, user_id: Uuid) -> Result<Vec<Server>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.servers
            .values()
            .filter(|s| s.owner_id == user_id)
            .cloned()
            .collect())
    }

    fn update(&mut self, server_id: Uuid, changes: UpdateServer) -> Result<Server, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let server = self.servers
            .get_mut(&server_id)
            .ok_or(DbError::NotFound)?;

        if let Some(name) = changes.name {
            server.name = name;
        }
        if let Some(icon_url) = changes.icon_url {
            server.icon_url = Some(icon_url);
        }

        Ok(server.clone())
    }

    fn delete(&mut self, server_id: Uuid) -> Result<bool, DbError> {
        if self.should_fail {
            return Err(DbError::DeleteError("Simulated DB error".to_string()));
        }
        Ok(self.servers.remove(&server_id).is_some())
    }

    fn update_owner(&mut self, server_id: Uuid, new_owner_id: Uuid) -> Result<Server, DbError> {
    if self.should_fail {
        return Err(DbError::ConnectionError("Simulated DB error".to_string()));
    }

    let server = self.servers
        .get_mut(&server_id)
        .ok_or(DbError::NotFound)?;

    server.owner_id = new_owner_id;

    Ok(server.clone())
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
    fn create(&mut self, new_member: NewMember) -> Result<Member, DbError> {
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

    fn update_role(&mut self, server_id: Uuid, user_id: Uuid, changes: UpdateMember) -> Result<Member, DbError> {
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
    fn test_create_server_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

        let owner_id = Uuid::new_v4();
        let request = CreateServerRequest {
            name: "My Server".to_string(),
            icon_url: None,
        };

        let result = service.create_server(owner_id, request);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.name, "My Server");
        assert_eq!(server.owner_id, owner_id);
    }

    #[test]
    fn test_list_user_servers_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server1_id = Uuid::new_v4();
        let server2_id = Uuid::new_v4();

        // Ajouter des serveurs
        server_repo.add_server(Server {
            id: server1_id,
            name: "Server 1".to_string(),
            icon_url: None,
            owner_id: user_id,
        });
        server_repo.add_server(Server {
            id: server2_id,
            name: "Server 2".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        // Ajouter l'utilisateur comme membre des deux serveurs
        member_repo.add_member(Member {
            server_id: server1_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        });
        member_repo.add_member(Member {
            server_id: server2_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.list_user_servers(user_id);

        assert!(result.is_ok());
        let servers = result.unwrap();
        assert_eq!(servers.len(), 2);
    }

    #[test]
    fn test_get_server_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Test Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.get_server(server_id, user_id);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.id, server_id);
    }

    #[test]
    fn test_update_server_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Old Name".to_string(),
            icon_url: None,
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let request = UpdateServerRequest {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = service.update_server(server_id, owner_id, request);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.name, "New Name");
    }

    #[test]
    fn test_delete_server_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "To Delete".to_string(),
            icon_url: None,
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.delete_server(server_id, owner_id);

        assert!(result.is_ok());
    }

    #[test]
    fn test_join_server_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Public Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.join_server(server_id, user_id);

        assert!(result.is_ok());
        let member = result.unwrap();
        assert_eq!(member.server_id, server_id);
        assert_eq!(member.user_id, user_id);
        assert_eq!(member.role, 0); // ROLE_MEMBER
    }

    #[test]
    fn test_leave_server_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.leave_server(server_id, user_id);

        assert!(result.is_ok());
    }

    #[test]
    fn test_list_members_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });
        member_repo.add_member(Member {
            server_id,
            user_id: Uuid::new_v4(),
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.list_members(server_id, user_id);

        assert!(result.is_ok());
        let members = result.unwrap();
        assert_eq!(members.len(), 2);
    }

    #[test]
    fn test_update_member_role_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let target_user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id: target_user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let request = UpdateMemberRoleRequest { role: 1 }; // ROLE_ADMIN

        let result = service.update_member_role(server_id, owner_id, target_user_id, request);

        assert!(result.is_ok());
        let member = result.unwrap();
        assert_eq!(member.role, 1);
    }
}


#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_get_server_not_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.get_server(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotMember));
    }

    #[test]
    fn test_update_server_unauthorized() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let non_owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let request = UpdateServerRequest {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = service.update_server(server_id, non_owner_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_delete_server_unauthorized() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let non_owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.delete_server(server_id, non_owner_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_join_server_already_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.join_server(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::AlreadyMember));
    }

    #[test]
    fn test_leave_server_as_owner() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.leave_server(server_id, owner_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::CannotLeaveAsOwner));
    }

    #[test]
    fn test_leave_server_not_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.leave_server(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotMember));
    }

    #[test]
    fn test_list_members_not_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.list_members(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotMember));
    }

    #[test]
    fn test_update_member_role_unauthorized() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let non_owner_id = Uuid::new_v4();
        let target_user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id: target_user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let request = UpdateMemberRoleRequest { role: 1 };

        let result = service.update_member_role(server_id, non_owner_id, target_user_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_update_member_role_target_not_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let target_user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let request = UpdateMemberRoleRequest { role: 1 };

        let result = service.update_member_role(server_id, owner_id, target_user_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotMember));
    }

    #[test]
    fn test_get_server_not_found() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.get_server(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotFound));
    }

    #[test]
    fn test_join_server_not_found() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.join_server(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotFound));
    }
}


#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_list_user_servers_empty() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.list_user_servers(user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_list_members_empty() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.list_members(server_id, user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_create_server_with_icon() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let request = CreateServerRequest {
            name: "Server with Icon".to_string(),
            icon_url: Some("https://example.com/icon.png".to_string()),
        };

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.create_server(owner_id, request);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.icon_url, Some("https://example.com/icon.png".to_string()));
    }

    #[test]
    fn test_update_server_partial() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Old Name".to_string(),
            icon_url: Some("old_icon.png".to_string()),
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let request = UpdateServerRequest {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = service.update_server(server_id, owner_id, request);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.name, "New Name");
    }
}

#[cfg(test)]
mod kick_member_tests {
    use super::*;

    #[test]
    fn test_kick_member_as_owner() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: 2,
            joined_date: Utc::now(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id: target_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, owner_id, target_id);

        assert!(result.is_ok());
    }

    #[test]
    fn test_kick_member_as_admin() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin_id,
            role: 1,
            joined_date: Utc::now(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id: target_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, admin_id, target_id);

        assert!(result.is_ok());
    }

    #[test]
    fn test_kick_member_self_not_allowed() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, user_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_kick_member_as_regular_member_unauthorized() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let member_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: member_id,
            role: 0,
            joined_date: Utc::now(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id: target_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, member_id, target_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_kick_member_higher_role_unauthorized() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin_id = Uuid::new_v4();
        let owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin_id,
            role: 1,
            joined_date: Utc::now(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, admin_id, owner_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_kick_member_actor_not_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let actor_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, actor_id, target_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotMember));
    }

    #[test]
    fn test_kick_member_target_not_found() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, admin_id, target_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotFound));
    }

    #[test]
    fn test_kick_member_equal_role_unauthorized() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let admin1 = Uuid::new_v4();
        let admin2 = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id: admin1,
            role: 1,
            joined_date: Utc::now(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id: admin2,
            role: 1,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.kick_member(server_id, admin1, admin2);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }
}

#[cfg(test)]
mod transfer_ownership_tests {
    use super::*;

    #[test]
    fn test_transfer_ownership_success() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let new_owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: 2,
            joined_date: Utc::now(),
        });

        member_repo.add_member(Member {
            server_id,
            user_id: new_owner_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.transfer_ownership(server_id, owner_id, new_owner_id);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.owner_id, new_owner_id);
    }

    #[test]
    fn test_transfer_ownership_not_owner() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let non_owner_id = Uuid::new_v4();
        let new_owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.transfer_ownership(server_id, non_owner_id, new_owner_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::Unauthorized));
    }

    #[test]
    fn test_transfer_ownership_server_not_found() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.transfer_ownership(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotFound));
    }

    #[test]
    fn test_transfer_ownership_new_owner_not_member() {
        let mut server_repo = MockServerRepository::new();
        let mut member_repo = MockMemberRepository::new();

        let owner_id = Uuid::new_v4();
        let new_owner_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        server_repo.add_server(Server {
            id: server_id,
            name: "Server".to_string(),
            icon_url: None,
            owner_id,
        });

        member_repo.add_member(Member {
            server_id,
            user_id: owner_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);
        let result = service.transfer_ownership(server_id, owner_id, new_owner_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ServerError::NotMember));
    }
}