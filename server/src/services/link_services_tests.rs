use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::traits::{LinkRepository, DbError};
use crate::services::link_services::{LinkService, LinkServiceError};
use uuid::Uuid;
use std::collections::HashMap;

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
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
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
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let duration = 3600; // 1 heure

        let result = service.create_link(server_id, duration);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert_eq!(link.server_id, server_id);
        assert_eq!(link.duration, duration);
    }

    #[test]
    fn test_create_link_with_different_durations() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        // Lien court (1h)
        let link1 = service.create_link(server_id, 3600).unwrap();
        assert_eq!(link1.duration, 3600);

        // Lien moyen (24h)
        let link2 = service.create_link(server_id, 86400).unwrap();
        assert_eq!(link2.duration, 86400);

        // Lien long (7j)
        let link3 = service.create_link(server_id, 604800).unwrap();
        assert_eq!(link3.duration, 604800);
    }

    #[test]
    fn test_get_links_by_server_success() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        // Crée plusieurs liens pour le même serveur
        service.create_link(server_id, 3600).unwrap();
        service.create_link(server_id, 7200).unwrap();
        service.create_link(server_id, 10800).unwrap();

        let result = service.get_links_by_server(server_id);

        assert!(result.is_ok());
        let links = result.unwrap();
        assert_eq!(links.len(), 3);
    }

    #[test]
    fn test_get_link_by_id_success() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let created_link = service.create_link(server_id, 3600).unwrap();

        let result = service.get_link_by_id(created_link.id);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert!(link.is_some());
        let link = link.unwrap();
        assert_eq!(link.id, created_link.id);
        assert_eq!(link.server_id, server_id);
    }

    #[test]
    fn test_update_link_success() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let link = service.create_link(server_id, 3600).unwrap();

        // Met à jour la durée
        let changes = UpdateLink { duration: Some(7200) };
        let result = service.update_link(link.id, changes);

        assert!(result.is_ok());
        let updated_link = result.unwrap();
        assert_eq!(updated_link.duration, 7200);
    }

    #[test]
    fn test_delete_link_success() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let link = service.create_link(server_id, 3600).unwrap();

        let result = service.delete_link(link.id);

        assert!(result.is_ok());
        assert!(result.unwrap());

        // Vérifie que le lien n'existe plus
        let find_result = service.get_link_by_id(link.id).unwrap();
        assert!(find_result.is_none());
    }
}

#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_create_link_database_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.create_link(server_id, 3600);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::ConnectionError(_)));
    }

    #[test]
    fn test_get_link_by_id_not_found() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let random_id = Uuid::new_v4();

        let result = service.get_link_by_id(random_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_get_links_by_server_database_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.get_links_by_server(server_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::ConnectionError(_)));
    }

    #[test]
    fn test_update_link_not_found() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let random_id = Uuid::new_v4();
        let changes = UpdateLink { duration: Some(7200) };

        let result = service.update_link(random_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::NotFound));
    }

    #[test]
    fn test_update_link_database_error() {
        let mut repo = MockLinkRepository::new();
        
        // Créer le link
        let link = {
            let mut service = LinkService::new(&mut repo);
            service.create_link(Uuid::new_v4(), 3600).unwrap()
        };
    
        // Simuler l'échec
        repo.simulate_failure();
    
        // Tester l'erreur
        let mut service = LinkService::new(&mut repo);
        let changes = UpdateLink { duration: Some(7200) };
        let result = service.update_link(link.id, changes);
    
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::ConnectionError(_)));
    }

    #[test]
    fn test_delete_link_not_found() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let random_id = Uuid::new_v4();

        let result = service.delete_link(random_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
    }

    #[test]
    fn test_delete_link_database_error() {
        let mut repo = MockLinkRepository::new();
        repo.simulate_failure();
        let mut service = LinkService::new(&mut repo);

        let random_id = Uuid::new_v4();

        let result = service.delete_link(random_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), LinkServiceError::ConnectionError(_)));
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_get_links_empty_server() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.get_links_by_server(server_id);

        assert!(result.is_ok());
        let links = result.unwrap();
        assert_eq!(links.len(), 0);
    }

    #[test]
    fn test_create_link_with_zero_duration() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.create_link(server_id, 0);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert_eq!(link.duration, 0);
    }

    #[test]
    fn test_create_link_with_negative_duration() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.create_link(server_id, -100);

        assert!(result.is_ok());
        let link = result.unwrap();
        assert_eq!(link.duration, -100);
    }

    #[test]
    fn test_multiple_links_same_server() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();

        for i in 1..=10 {
            service.create_link(server_id, i * 3600).unwrap();
        }

        let links = service.get_links_by_server(server_id).unwrap();
        assert_eq!(links.len(), 10);
    }

    #[test]
    fn test_update_link_duration_to_same_value() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let link = service.create_link(server_id, 3600).unwrap();

        let changes = UpdateLink { duration: Some(3600) };
        let result = service.update_link(link.id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration, 3600);
    }

    #[test]
    fn test_delete_already_deleted_link() {
        let mut repo = MockLinkRepository::new();
        let mut service = LinkService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let link = service.create_link(server_id, 3600).unwrap();

        let first_delete = service.delete_link(link.id).unwrap();
        assert!(first_delete);

        let second_delete = service.delete_link(link.id).unwrap();
        assert!(!second_delete);
    }
}