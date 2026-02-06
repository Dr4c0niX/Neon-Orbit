use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::traits::{LinkRepository, DbError};
use uuid::Uuid;
use std::collections::HashMap;

struct MockLinkRepository {
    links: HashMap<Uuid, Link>, // Key = link_id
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



#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_create_link_success() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "ABC123".to_string(),
        };

        let result = repo.create(new_link);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert_eq!(link.server_id, server_id);
        assert_eq!(link.code, "ABC123");
    }

    #[test]
    fn test_create_link_with_different_codes() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        let new_link1 = NewLink {
            server_id,
            code: "SHORT".to_string(),
        };

        let new_link2 = NewLink {
            server_id,
            code: "VERYLONGCODE1234".to_string(),
        };

        let result1 = repo.create(new_link1);
        let result2 = repo.create(new_link2);

        assert!(result1.is_ok());
        assert_eq!(result1.unwrap().code, "SHORT");
        
        assert!(result2.is_ok());
        assert_eq!(result2.unwrap().code, "VERYLONGCODE1234");
    }

    #[test]
    fn test_find_by_id_success() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "FINDME".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        let result = repo.find_by_id(link_id);

        assert!(result.is_ok());
        let found = result.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, link_id);
    }

    #[test]
    fn test_find_by_code_success() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "MYCODE123".to_string(),
        };

        repo.create(new_link).unwrap();

        let result = repo.find_by_code("MYCODE123");

        assert!(result.is_ok());
        let found = result.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().code, "MYCODE123");
    }

    #[test]
    fn test_find_by_code_not_found() {
        let mut repo = MockLinkRepository::new();

        let result = repo.find_by_code("NOTEXIST");

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_id_not_found() {
        let mut repo = MockLinkRepository::new();

        let random_id = Uuid::new_v4();
        let result = repo.find_by_id(random_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_server_with_links() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        let link1 = NewLink {
            server_id,
            code: "LINK1".to_string(),
        };
        let link2 = NewLink {
            server_id,
            code: "LINK2".to_string(),
        };

        repo.create(link1).unwrap();
        repo.create(link2).unwrap();

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        let links = result.unwrap();
        assert_eq!(links.len(), 2);
    }

    #[test]
    fn test_find_by_server_empty() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_find_by_server_filters_correctly() {
        let mut repo = MockLinkRepository::new();

        let server1 = Uuid::new_v4();
        let server2 = Uuid::new_v4();

        repo.create(NewLink {
            server_id: server1,
            code: "SERVER1A".to_string(),
        }).unwrap();
        repo.create(NewLink {
            server_id: server1,
            code: "SERVER1B".to_string(),
        }).unwrap();
        repo.create(NewLink {
            server_id: server2,
            code: "SERVER2".to_string(),
        }).unwrap();

        let result = repo.find_by_server(server1);

        assert!(result.is_ok());
        let links = result.unwrap();
        assert_eq!(links.len(), 2);
        assert!(links.iter().all(|l| l.server_id == server1));
    }

    #[test]
    fn test_update_link_code_success() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "OLDCODE".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        let update = UpdateLink {
            code: Some("NEWCODE".to_string()),
        };

        let result = repo.update(link_id, update);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.code, "NEWCODE");
    }

    #[test]
    fn test_update_link_with_none() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "UNCHANGED".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        let update = UpdateLink { code: None };

        let result = repo.update(link_id, update);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.code, "UNCHANGED");
    }

    #[test]
    fn test_delete_link_success() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "DELETE_ME".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        let result = repo.delete(link_id);

        assert!(result.is_ok());
        assert!(result.unwrap());

        let found = repo.find_by_id(link_id).unwrap();
        assert!(found.is_none());
    }

    #[test]
    fn test_delete_link_not_found() {
        let mut repo = MockLinkRepository::new();

        let random_id = Uuid::new_v4();
        let result = repo.delete(random_id);

        assert!(result.is_ok());
        assert!(!result.unwrap());
    }
}



#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_create_link_connection_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let new_link = NewLink {
            server_id: Uuid::new_v4(),
            code: "ERROR".to_string(),
        };

        let result = repo.create(new_link);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_id_connection_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_id(Uuid::new_v4());

        assert!(result.is_err());
    }

    #[test]
    fn test_find_by_code_connection_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_code("TEST");

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_server_connection_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_server(Uuid::new_v4());

        assert!(result.is_err());
    }

    #[test]
    fn test_update_link_not_found() {
        let mut repo = MockLinkRepository::new();

        let random_id = Uuid::new_v4();
        let update = UpdateLink {
            code: Some("NEWCODE".to_string()),
        };

        let result = repo.update(random_id, update);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::NotFound));
    }

    #[test]
    fn test_update_link_connection_error() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "TEST".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        repo.simulate_failure();

        let update = UpdateLink {
            code: Some("NEWCODE".to_string()),
        };

        let result = repo.update(link_id, update);

        assert!(result.is_err());
    }

    #[test]
    fn test_delete_link_delete_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let result = repo.delete(Uuid::new_v4());

        assert!(result.is_err());
    }
}



#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_create_link_with_empty_code() {
        let mut repo = MockLinkRepository::new();

        let new_link = NewLink {
            server_id: Uuid::new_v4(),
            code: "".to_string(),
        };

        let result = repo.create(new_link);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().code, "");
    }

    #[test]
    fn test_find_by_code_case_sensitive() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "CaseSensitive".to_string(),
        };

        repo.create(new_link).unwrap();

        // Exact match
        let result1 = repo.find_by_code("CaseSensitive");
        assert!(result1.is_ok());
        assert!(result1.unwrap().is_some());

        // Different case - should not find
        let result2 = repo.find_by_code("casesensitive");
        assert!(result2.is_ok());
        assert!(result2.unwrap().is_none());
    }

    #[test]
    fn test_update_link_to_empty_code() {
        let mut repo = MockLinkRepository::new();

        let new_link = NewLink {
            server_id: Uuid::new_v4(),
            code: "ORIGINAL".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        let update = UpdateLink {
            code: Some("".to_string()),
        };

        let result = repo.update(link_id, update);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().code, "");
    }

    #[test]
    fn test_find_by_server_with_single_link() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            code: "SINGLE".to_string(),
        };

        repo.create(new_link).unwrap();

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_find_by_server_with_many_links() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        for i in 0..10 {
            let new_link = NewLink {
                server_id,
                code: format!("CODE{}", i),
            };
            repo.create(new_link).unwrap();
        }

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 10);
    }

    #[test]
    fn test_create_multiple_links_same_server() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        let link1 = repo.create(NewLink {
            server_id,
            code: "FIRST".to_string(),
        }).unwrap();

        let link2 = repo.create(NewLink {
            server_id,
            code: "SECOND".to_string(),
        }).unwrap();

        assert_ne!(link1.id, link2.id);
        assert_eq!(link1.server_id, link2.server_id);

        let all_links = repo.find_by_server(server_id).unwrap();
        assert_eq!(all_links.len(), 2);
    }

    #[test]
    fn test_update_link_to_very_long_code() {
        let mut repo = MockLinkRepository::new();

        let new_link = NewLink {
            server_id: Uuid::new_v4(),
            code: "SHORT".to_string(),
        };

        let created = repo.create(new_link).unwrap();
        let link_id = created.id;

        let long_code = "A".repeat(16); // Max 16 caractères
        let update = UpdateLink {
            code: Some(long_code.clone()),
        };

        let result = repo.update(link_id, update);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().code, long_code);
    }

    #[test]
    fn test_unique_codes_different_servers() {
        let mut repo = MockLinkRepository::new();

        let server1 = Uuid::new_v4();
        let server2 = Uuid::new_v4();

        repo.create(NewLink {
            server_id: server1,
            code: "SAMECODEDIFFERENTSERVER".to_string(),
        }).unwrap();

        // Même code mais serveur différent - devrait être accepté dans un vrai système
        // mais notre mock l'accepte car on ne vérifie pas l'unicité globale
        let result = repo.create(NewLink {
            server_id: server2,
            code: "SAMECODEDIFFERENTSERVER".to_string(),
        });

        assert!(result.is_ok());
    }
}