use crate::models::member::{Member, NewMember, UpdateMember};
use crate::repositories::traits::{MemberRepository, DbError};
use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;


struct MockMemberRepository {
    members: HashMap<(Uuid, Uuid), Member>,
    should_fail: bool,
}

impl MockMemberRepository {
    fn new() -> Self {
        Self {
            members: HashMap::new(),
            should_fail: false,
        }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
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

        // Vérifie si le membre existe déjà
        let key = (new_member.server_id, new_member.user_id);
        if self.members.contains_key(&key) {
            return Err(DbError::AlreadyExists);
        }

        // Crée le membre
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

        let key = (server_id, user_id);
        let member = self.members
            .get_mut(&key)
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
    fn test_create_member_success() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let new_member = NewMember {
            server_id,
            user_id,
            // 2: role membre
            role: 2,
            joined_date: Utc::now(),
        };

        let result = repo.create(new_member);

        assert!(result.is_ok());
        let member = result.unwrap();
        assert_eq!(member.server_id, server_id);
        assert_eq!(member.user_id, user_id);
        assert_eq!(member.role, 2);
    }

    #[test]
    fn test_create_member_with_owner_role() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let new_member = NewMember {
            server_id,
            user_id,
            // 0 : role Owner
            role: 0, 
            joined_date: Utc::now(),
        };

        let result = repo.create(new_member);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, 0);
    }

    #[test]
    fn test_create_member_with_admin_role() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let new_member = NewMember {
            server_id,
            user_id,
            // 1 : Role Admin
            role: 1,
            joined_date: Utc::now(),
        };

        let result = repo.create(new_member);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, 1);
    }

    #[test]
    fn test_find_by_server_and_user_found() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member.clone());

        let result = repo.find_by_server_and_user(server_id, user_id);

        assert!(result.is_ok());
        let found = result.unwrap();
        assert!(found.is_some());
        let found_member = found.unwrap();
        assert_eq!(found_member.server_id, server_id);
        assert_eq!(found_member.user_id, user_id);
    }

    #[test]
    fn test_find_by_server_and_user_not_found() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let result = repo.find_by_server_and_user(server_id, user_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_server_with_members() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user1 = Uuid::new_v4();
        let user2 = Uuid::new_v4();
        let user3 = Uuid::new_v4();

        repo.add_member(Member {
            server_id,
            user_id: user1,
            role: 0,
            joined_date: Utc::now(),
        });
        repo.add_member(Member {
            server_id,
            user_id: user2,
            role: 1,
            joined_date: Utc::now(),
        });
        repo.add_member(Member {
            server_id,
            user_id: user3,
            role: 2,
            joined_date: Utc::now(),
        });

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        let members = result.unwrap();
        assert_eq!(members.len(), 3);
    }

    #[test]
    fn test_find_by_server_empty() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_find_servers_by_user_with_servers() {
        let mut repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server1 = Uuid::new_v4();
        let server2 = Uuid::new_v4();

        repo.add_member(Member {
            server_id: server1,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });
        repo.add_member(Member {
            server_id: server2,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let result = repo.find_servers_by_user(user_id);

        assert!(result.is_ok());
        let servers = result.unwrap();
        assert_eq!(servers.len(), 2);
    }

    #[test]
    fn test_find_servers_by_user_empty() {
        let mut repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();

        let result = repo.find_servers_by_user(user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_update_role_success() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        let changes = UpdateMember { role: Some(1) }; 

        let result = repo.update_role(server_id, user_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.role, 1);
    }

    #[test]
    fn test_update_role_promote_to_admin() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        let changes = UpdateMember { role: Some(1) };

        let result = repo.update_role(server_id, user_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, 1);
    }

    #[test]
    fn test_update_role_demote_to_member() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        let changes = UpdateMember { role: Some(2) };

        let result = repo.update_role(server_id, user_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, 2);
    }

    #[test]
    fn test_delete_member_success() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        let result = repo.delete(server_id, user_id);

        assert!(result.is_ok());
        assert!(result.unwrap());

        // Vérifie qu'il n'existe plus
        let find_result = repo.find_by_server_and_user(server_id, user_id).unwrap();
        assert!(find_result.is_none());
    }

    #[test]
    fn test_delete_member_not_found() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let result = repo.delete(server_id, user_id);

        assert!(result.is_ok());
        assert!(!result.unwrap());
    }
}


#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_create_member_already_exists() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        let new_member = NewMember {
            server_id,
            user_id,
            role: 1,
            joined_date: Utc::now(),
        };

        let result = repo.create(new_member);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::AlreadyExists));
    }

    #[test]
    fn test_create_member_connection_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();

        let new_member = NewMember {
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            role: 2,
            joined_date: Utc::now(),
        };

        let result = repo.create(new_member);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_server_and_user_connection_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_server_and_user(Uuid::new_v4(), Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_server_connection_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_server(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_servers_by_user_connection_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();

        let result = repo.find_servers_by_user(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_update_role_member_not_found() {
        let mut repo = MockMemberRepository::new();

        let changes = UpdateMember { role: Some(1) };

        let result = repo.update_role(Uuid::new_v4(), Uuid::new_v4(), changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::NotFound));
    }

    #[test]
    fn test_update_role_connection_error() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        repo.simulate_failure();

        let changes = UpdateMember { role: Some(1) };

        let result = repo.update_role(server_id, user_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_delete_member_delete_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();

        let result = repo.delete(Uuid::new_v4(), Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::DeleteError(_)));
    }
}


#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_find_by_server_with_single_member() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        repo.add_member(Member {
            server_id,
            user_id,
            role: 0,
            joined_date: Utc::now(),
        });

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_find_servers_by_user_with_single_server() {
        let mut repo = MockMemberRepository::new();

        let user_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        repo.add_member(Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        });

        let result = repo.find_servers_by_user(user_id);

        assert!(result.is_ok());
        let servers = result.unwrap();
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0], server_id);
    }

    #[test]
    fn test_update_role_with_none() {
        let mut repo = MockMemberRepository::new();

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let member = Member {
            server_id,
            user_id,
            role: 2,
            joined_date: Utc::now(),
        };
        repo.add_member(member);

        let changes = UpdateMember { role: None };

        let result = repo.update_role(server_id, user_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, 2);
    }
}