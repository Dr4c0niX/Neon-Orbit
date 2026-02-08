use crate::models::link::{Link, NewLink, UpdateLink};
use crate::models::member::{Member, NewMember, UpdateMember};
use crate::models::server::{Server, NewServer, UpdateServer};
use crate::repositories::traits::{LinkRepository, MemberRepository, ServerRepository, DbError};
use crate::services::link_services::{LinkService, LinkServiceError};
use uuid::Uuid;
use std::collections::HashMap;
use chrono::Utc;

// ============================================================================
// MOCK LINK REPOSITORY
// ============================================================================
struct MockLinkRepository {
    links: HashMap<Uuid, Link>,
    should_fail: bool,
}

impl MockLinkRepository {
    fn new() -> Self {
        Self {
            links: HashMap::new(),
            should_fail: false,
        }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
    }

    fn add_link(&mut self, link: Link) {
        self.links.insert(link.id, link);
    }
}

impl LinkRepository for MockLinkRepository {
    fn create(&mut self, new_link: NewLink) -> Result<Link, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let link = Link {
            id: Uuid::new_v4(),
            server_id: new_link.server_id,
            code: new_link.code,
        };

        self.links.insert(link.id, link.clone());
        Ok(link)
    }

    fn find_by_id(&mut self, link_id: Uuid) -> Result<Option<Link>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.links.get(&link_id).cloned())
    }

    fn find_by_code(&mut self, code: &str) -> Result<Option<Link>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.links
            .values()
            .find(|l| l.code == code)
            .cloned())
    }

    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Link>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.links
            .values()
            .filter(|l| l.server_id == server_id)
            .cloned()
            .collect())
    }

    fn update(&mut self, link_id: Uuid, changes: UpdateLink) -> Result<Link, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        let link = self.links
            .get_mut(&link_id)
            .ok_or(DbError::NotFound)?;

        if let Some(code) = changes.code {
            link.code = code;
        }

        Ok(link.clone())
    }

    fn delete(&mut self, link_id: Uuid) -> Result<bool, DbError> {
        if self.should_fail {
            return Err(DbError::DeleteError("Simulated DB error".to_string()));
        }
        Ok(self.links.remove(&link_id).is_some())
    }
}

// ============================================================================
// MOCK MEMBER REPOSITORY
// ============================================================================
struct MockMemberRepository {
    members: HashMap<(Uuid, Uuid), Member>, // (server_id, user_id)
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

        let key = (new_member.server_id, new_member.user_id);
        if self.members.contains_key(&key) {
            return Err(DbError::AlreadyExists);
        }

        let member = Member {
            server_id: new_member.server_id,
            user_id: new_member.user_id,
            role: new_member.role,
            joined_date: new_member.joined_date,
        };

        self.members.insert(key, member.clone());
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

// ============================================================================
// MOCK SERVER REPOSITORY
// ============================================================================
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

    fn find_by_user(&mut self, _user_id: Uuid) -> Result<Vec<Server>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(Vec::new())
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

// ============================================================================
// TESTS
// ============================================================================
#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_create_link_as_admin() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Ajouter le membre comme admin (role 1)
        let member = Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.create_link(server_id, user_id);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert_eq!(link.server_id, server_id);
        assert!(!link.code.is_empty());
    }

    #[test]
    fn test_create_link_as_owner() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Ajouter le membre comme owner (role 2)
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.create_link(server_id, user_id);

        assert!(result.is_ok());
    }

    #[test]
    fn test_join_with_code_success() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Créer un serveur
        let server = Server {
            id: server_id,
            name: "Test Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };
        server_repo.add_server(server);

        // Créer un lien
        let link = Link {
            id: Uuid::new_v4(),
            server_id,
            code: "JOINCODE".to_string(),
        };
        link_repo.add_link(link);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.join_with_code("JOINCODE", user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), server_id);
    }

    #[test]
    fn test_get_links_by_server_as_admin() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Membre admin
        let member = Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        // Ajouter des liens
        link_repo.add_link(Link {
            id: Uuid::new_v4(),
            server_id,
            code: "LINK1".to_string(),
        });
        link_repo.add_link(Link {
            id: Uuid::new_v4(),
            server_id,
            code: "LINK2".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.get_links_by_server(server_id, user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[test]
    fn test_update_link_as_admin() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        // Membre admin
        let member = Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        // Lien existant
        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "OLDCODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.update_link(link_id, user_id);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_ne!(updated.code, "OLDCODE"); // Le code a changé
    }

    #[test]
    fn test_delete_link_as_admin() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        // Membre admin
        let member = Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        // Lien existant
        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "DELETE_ME".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.delete_link(link_id, user_id);

        assert!(result.is_ok());
        assert!(result.unwrap());
    }
}

#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_create_link_as_member_unauthorized() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Membre normal (role 0)
        let member = Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.create_link(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::Unauthorized));
    }

    #[test]
    fn test_create_link_not_member() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.create_link(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotMember));
    }

    #[test]
    fn test_join_with_code_invalid_code() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let user_id = Uuid::new_v4();

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.join_with_code("INVALID", user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotFound));
    }

    #[test]
    fn test_join_with_code_already_member() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Serveur existe
        let server = Server {
            id: server_id,
            name: "Test Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };
        server_repo.add_server(server);

        // Lien existe
        let link = Link {
            id: Uuid::new_v4(),
            server_id,
            code: "JOINCODE".to_string(),
        };
        link_repo.add_link(link);

        // L'utilisateur est déjà membre
        let member = Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.join_with_code("JOINCODE", user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::AlreadyExists));
    }

    #[test]
    fn test_get_links_by_server_as_member_unauthorized() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Membre normal (role 0)
        let member = Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.get_links_by_server(server_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::Unauthorized));
    }

    #[test]
    fn test_delete_link_not_found() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.delete_link(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotFound));
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_get_links_empty_server() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Membre admin
        let member = Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };
        member_repo.add_member(member);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.get_links_by_server(server_id, user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_join_with_code_server_not_found() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let link = Link {
            id: Uuid::new_v4(),
            server_id,
            code: "ORPHAN".to_string(),
        };
        link_repo.add_link(link);

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

        let result = service.join_with_code("ORPHAN", user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::ServerNotFound));
    }

    #[test]
    fn test_get_link_by_id_as_admin() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        });

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "TESTCODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.get_link_by_id(link_id, user_id);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert!(link.is_some());
        assert_eq!(link.unwrap().code, "TESTCODE");
    }

    #[test]
    fn test_get_link_by_id_not_found() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let user_id = Uuid::new_v4();

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.get_link_by_id(Uuid::new_v4(), user_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_get_link_by_id_unauthorized_member() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "TESTCODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.get_link_by_id(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::Unauthorized));
    }

    #[test]
    fn test_get_link_by_id_not_member() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "TESTCODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.get_link_by_id(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotMember));
    }

    #[test]
    fn test_update_link_not_found() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let user_id = Uuid::new_v4();

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.update_link(Uuid::new_v4(), user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotFound));
    }

    #[test]
    fn test_update_link_not_member() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "CODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.update_link(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotMember));
    }

    #[test]
    fn test_update_link_unauthorized() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "CODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.update_link(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::Unauthorized));
    }

    #[test]
    fn test_delete_link_not_member() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "CODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.delete_link(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotMember));
    }

    #[test]
    fn test_delete_link_unauthorized() {
        let mut link_repo = MockLinkRepository::new();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        link_repo.add_link(Link {
            id: link_id,
            server_id,
            code: "CODE".to_string(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.delete_link(link_id, user_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::Unauthorized));
    }

    #[test]
    fn test_create_link_db_error() {
        let mut link_repo = MockLinkRepository::new();
        link_repo.simulate_failure();
        let mut member_repo = MockMemberRepository::new();
        let mut server_repo = MockServerRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        member_repo.add_member(Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);
        let result = service.create_link(server_id, user_id);

        assert!(result.is_err());
    }

    #[test]
    fn test_link_service_error_from_db_error() {
        let err: LinkServiceError = DbError::NotFound.into();
        assert!(matches!(err, LinkServiceError::NotFound));

        let err2: LinkServiceError = DbError::AlreadyExists.into();
        assert!(matches!(err2, LinkServiceError::AlreadyExists));

        let err3: LinkServiceError = DbError::ConnectionError("test".into()).into();
        assert!(matches!(err3, LinkServiceError::ConnectionError(_)));

        let err4: LinkServiceError = DbError::DeleteError("test".into()).into();
        assert!(matches!(err4, LinkServiceError::DatabaseError(_)));
    }
}