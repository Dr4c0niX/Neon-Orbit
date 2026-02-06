use crate::models::server::{Server, NewServer, UpdateServer};
use crate::repositories::traits::{ServerRepository, DbError};
use uuid::Uuid;
use std::collections::HashMap;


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

    fn simulate_failure(&mut self) {
        self.should_fail = true;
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


#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_create_server_success() {
        let mut repo = MockServerRepository::new();

        let owner_id = Uuid::new_v4();
        let new_server = NewServer {
            name: "My Server".to_string(),
            icon_url: None,
            owner_id,
        };

        let result = repo.create(new_server);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.name, "My Server");
        assert_eq!(server.owner_id, owner_id);
    }

    #[test]
    fn test_create_server_with_icon() {
        let mut repo = MockServerRepository::new();

        let new_server = NewServer {
            name: "Gaming Server".to_string(),
            icon_url: Some("https://example.com/icon.png".to_string()),
            owner_id: Uuid::new_v4(),
        };

        let result = repo.create(new_server);

        assert!(result.is_ok());
        let server = result.unwrap();
        assert_eq!(server.icon_url, Some("https://example.com/icon.png".to_string()));
    }

    #[test]
    fn test_find_by_id_success() {
        let mut repo = MockServerRepository::new();

        let server = Server {
            id: Uuid::new_v4(),
            name: "Test Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };
        let server_id = server.id;
        repo.add_server(server);

        let result = repo.find_by_id(server_id);

        assert!(result.is_ok());
        let found = result.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, server_id);
    }

    #[test]
    fn test_find_by_user_success() {
        let mut repo = MockServerRepository::new();

        let owner_id = Uuid::new_v4();
        
        let server1 = Server {
            id: Uuid::new_v4(),
            name: "Server 1".to_string(),
            icon_url: None,
            owner_id,
        };
        let server2 = Server {
            id: Uuid::new_v4(),
            name: "Server 2".to_string(),
            icon_url: None,
            owner_id,
        };

        repo.add_server(server1);
        repo.add_server(server2);

        let result = repo.find_by_user(owner_id);

        assert!(result.is_ok());
        let servers = result.unwrap();
        assert_eq!(servers.len(), 2);
    }

    #[test]
    fn test_update_server_success() {
        let mut repo = MockServerRepository::new();

        let server = Server {
            id: Uuid::new_v4(),
            name: "Old Name".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };
        let server_id = server.id;
        repo.add_server(server);

        let changes = UpdateServer {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = repo.update(server_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.name, "New Name");
    }

    #[test]
    fn test_delete_server_success() {
        let mut repo = MockServerRepository::new();

        let server = Server {
            id: Uuid::new_v4(),
            name: "To Delete".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };
        let server_id = server.id;
        repo.add_server(server);

        let result = repo.delete(server_id);

        assert!(result.is_ok());
        assert!(result.unwrap());
        
        // Vérifie qu'il n'existe plus
        let find_result = repo.find_by_id(server_id).unwrap();
        assert!(find_result.is_none());
    }
}


#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_create_server_connection_error() {
        let mut repo = MockServerRepository::new();
        repo.simulate_failure();

        let new_server = NewServer {
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };

        let result = repo.create(new_server);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_id_not_found() {
        let mut repo = MockServerRepository::new();

        let random_id = Uuid::new_v4();
        let result = repo.find_by_id(random_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_id_connection_error() {
        let mut repo = MockServerRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_id(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_user_connection_error() {
        let mut repo = MockServerRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_user(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_update_server_not_found() {
        let mut repo = MockServerRepository::new();

        let changes = UpdateServer {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = repo.update(Uuid::new_v4(), changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::NotFound));
    }

    #[test]
    fn test_update_server_connection_error() {
        let mut repo = MockServerRepository::new();

        let server = Server {
            id: Uuid::new_v4(),
            name: "Server".to_string(),
            icon_url: None,
            owner_id: Uuid::new_v4(),
        };
        let server_id = server.id;
        repo.add_server(server);

        repo.simulate_failure();

        let changes = UpdateServer {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = repo.update(server_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_delete_server_not_found() {
        let mut repo = MockServerRepository::new();

        let result = repo.delete(Uuid::new_v4());

        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_delete_server_connection_error() {
        let mut repo = MockServerRepository::new();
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
    fn test_find_by_user_no_servers() {
        let mut repo = MockServerRepository::new();

        let result = repo.find_by_user(Uuid::new_v4());

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_update_server_partial() {
        let mut repo = MockServerRepository::new();

        let server = Server {
            id: Uuid::new_v4(),
            name: "Old Name".to_string(),
            icon_url: Some("old_icon.png".to_string()),
            owner_id: Uuid::new_v4(),
        };
        let server_id = server.id;
        repo.add_server(server);

        // Met à jour seulement le nom
        let changes = UpdateServer {
            name: Some("New Name".to_string()),
            icon_url: None,
        };

        let result = repo.update(server_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.name, "New Name");
        // L'icône devrait rester inchangée
    }
}