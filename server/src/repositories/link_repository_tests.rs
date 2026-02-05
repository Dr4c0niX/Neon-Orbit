use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::traits::{LinkRepository, DbError};
use uuid::Uuid;
use chrono::Utc;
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
            creation_date: new_link.creation_date,
            duration: new_link.duration,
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

        if let Some(duration) = changes.duration {
            link.duration = duration;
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
            creation_date: Utc::now(),
            duration: 3600, // 1 hour
        };

        let result = repo.create(new_link);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert_eq!(link.server_id, server_id);
        assert_eq!(link.duration, 3600);
    }

    #[test]
    fn test_create_link_with_zero_duration() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            creation_date: Utc::now(),
            duration: 0, // Permanent link
        };

        let result = repo.create(new_link);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration, 0);
    }

    #[test]
    fn test_create_link_with_long_duration() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            creation_date: Utc::now(),
            duration: 86400 * 7, // 7 days
        };

        let result = repo.create(new_link);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration, 86400 * 7);
    }

    #[test]
    fn test_find_by_id_success() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        let result = repo.find_by_id(link_id);

        assert!(result.is_ok());
        let found = result.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, link_id);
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

        let link1 = Link {
            id: Uuid::new_v4(),
            server_id,
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link2 = Link {
            id: Uuid::new_v4(),
            server_id,
            creation_date: Utc::now(),
            duration: 7200,
        };

        repo.add_link(link1);
        repo.add_link(link2);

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

        repo.add_link(Link {
            id: Uuid::new_v4(),
            server_id: server1,
            creation_date: Utc::now(),
            duration: 3600,
        });
        repo.add_link(Link {
            id: Uuid::new_v4(),
            server_id: server2,
            creation_date: Utc::now(),
            duration: 3600,
        });

        let result = repo.find_by_server(server1);

        assert!(result.is_ok());
        let links = result.unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].server_id, server1);
    }

    #[test]
    fn test_update_link_duration_success() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        let changes = UpdateLink {
            duration: Some(7200), // Change to 2 hours
        };

        let result = repo.update(link_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.duration, 7200);
    }

    #[test]
    fn test_update_link_with_none() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        let changes = UpdateLink { duration: None };

        let result = repo.update(link_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.duration, 3600); // Unchanged
    }

    #[test]
    fn test_delete_link_success() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        let result = repo.delete(link_id);

        assert!(result.is_ok());
        assert!(result.unwrap());

        // Vérifie qu'il n'existe plus
        let find_result = repo.find_by_id(link_id).unwrap();
        assert!(find_result.is_none());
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
            creation_date: Utc::now(),
            duration: 3600,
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
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_server_connection_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_server(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_update_link_not_found() {
        let mut repo = MockLinkRepository::new();

        let changes = UpdateLink {
            duration: Some(7200),
        };

        let result = repo.update(Uuid::new_v4(), changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::NotFound));
    }

    #[test]
    fn test_update_link_connection_error() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        repo.simulate_failure();

        let changes = UpdateLink {
            duration: Some(7200),
        };

        let result = repo.update(link_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_delete_link_delete_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();

        let result = repo.delete(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::DeleteError(_)));
    }
}



#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_create_link_with_negative_duration() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();
        let new_link = NewLink {
            server_id,
            creation_date: Utc::now(),
            duration: -1, // Invalid duration
        };

        let result = repo.create(new_link);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration, -1);
    }

    #[test]
    fn test_update_link_to_zero_duration() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        let changes = UpdateLink {
            duration: Some(0), // Make permanent
        };

        let result = repo.update(link_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration, 0);
    }

    #[test]
    fn test_find_by_server_with_single_link() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        repo.add_link(Link {
            id: Uuid::new_v4(),
            server_id,
            creation_date: Utc::now(),
            duration: 3600,
        });

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_find_by_server_with_many_links() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        for i in 0..10 {
            repo.add_link(Link {
                id: Uuid::new_v4(),
                server_id,
                creation_date: Utc::now(),
                duration: 3600 * (i + 1),
            });
        }

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 10);
    }

    #[test]
    fn test_create_multiple_links_same_server() {
        let mut repo = MockLinkRepository::new();

        let server_id = Uuid::new_v4();

        let link1 = NewLink {
            server_id,
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link2 = NewLink {
            server_id,
            creation_date: Utc::now(),
            duration: 7200,
        };

        let result1 = repo.create(link1);
        let result2 = repo.create(link2);

        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[test]
    fn test_update_link_to_very_long_duration() {
        let mut repo = MockLinkRepository::new();

        let link = Link {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            creation_date: Utc::now(),
            duration: 3600,
        };
        let link_id = link.id;
        repo.add_link(link);

        let changes = UpdateLink {
            duration: Some(86400 * 365), // 1 year
        };

        let result = repo.update(link_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration, 86400 * 365);
    }
}