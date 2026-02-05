use crate::models::channel::{Channel, NewChannel, UpdateChannel};
use crate::repositories::traits::{ChannelRepository, DbError};
use uuid::Uuid;
use std::collections::HashMap;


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

        // Vérifie si un channel avec le même nom existe déjà sur ce serveur
        let duplicate = self.channels
            .values()
            .any(|c| c.server_id == new_channel.server_id && c.name == new_channel.name);

        if duplicate {
            return Err(DbError::AlreadyExists);
        }

        // Crée le channel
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


#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_create_channel_success() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();
        let new_channel = NewChannel {
            server_id,
            name: "general".to_string(),
        };

        let result = repo.create(new_channel);

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "general");
        assert_eq!(channel.server_id, server_id);
    }

    #[test]
    fn test_create_multiple_channels_same_server() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();

        let channel1 = NewChannel {
            server_id,
            name: "general".to_string(),
        };
        let channel2 = NewChannel {
            server_id,
            name: "random".to_string(),
        };

        let result1 = repo.create(channel1);
        let result2 = repo.create(channel2);

        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[test]
    fn test_find_by_id_success() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();
        let channel = Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "general".to_string(),
        };
        let channel_id = channel.id;
        repo.add_channel(channel);

        let result = repo.find_by_id(channel_id);

        assert!(result.is_ok());
        let found = result.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, channel_id);
    }

    #[test]
    fn test_find_by_id_not_found() {
        let mut repo = MockChannelRepository::new();

        let random_id = Uuid::new_v4();
        let result = repo.find_by_id(random_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_server_with_channels() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();

        let channel1 = Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "general".to_string(),
        };
        let channel2 = Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "random".to_string(),
        };
        let channel3 = Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "announcements".to_string(),
        };

        repo.add_channel(channel1);
        repo.add_channel(channel2);
        repo.add_channel(channel3);

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        let channels = result.unwrap();
        assert_eq!(channels.len(), 3);
    }

    #[test]
    fn test_find_by_server_empty() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_find_by_server_filters_correctly() {
        let mut repo = MockChannelRepository::new();

        let server1 = Uuid::new_v4();
        let server2 = Uuid::new_v4();

        repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id: server1,
            name: "general".to_string(),
        });
        repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id: server2,
            name: "general".to_string(),
        });

        let result = repo.find_by_server(server1);

        assert!(result.is_ok());
        let channels = result.unwrap();
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].server_id, server1);
    }

    #[test]
    fn test_update_channel_success() {
        let mut repo = MockChannelRepository::new();

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            name: "Old Name".to_string(),
        };
        let channel_id = channel.id;
        repo.add_channel(channel);

        let changes = UpdateChannel {
            name: Some("New Name".to_string()),
        };

        let result = repo.update(channel_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.name, "New Name");
    }

    #[test]
    fn test_update_channel_with_none() {
        let mut repo = MockChannelRepository::new();

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            name: "Original Name".to_string(),
        };
        let channel_id = channel.id;
        repo.add_channel(channel);

        let changes = UpdateChannel { name: None };

        let result = repo.update(channel_id, changes);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.name, "Original Name"); // Unchanged
    }

    #[test]
    fn test_delete_channel_success() {
        let mut repo = MockChannelRepository::new();

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            name: "To Delete".to_string(),
        };
        let channel_id = channel.id;
        repo.add_channel(channel);

        let result = repo.delete(channel_id);

        assert!(result.is_ok());
        assert!(result.unwrap());

        // Vérifie qu'il n'existe plus
        let find_result = repo.find_by_id(channel_id).unwrap();
        assert!(find_result.is_none());
    }

    #[test]
    fn test_delete_channel_not_found() {
        let mut repo = MockChannelRepository::new();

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
    fn test_create_channel_duplicate_name() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "general".to_string(),
        };
        repo.add_channel(channel);

        let new_channel = NewChannel {
            server_id,
            name: "general".to_string(),
        };

        let result = repo.create(new_channel);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::AlreadyExists));
    }

    #[test]
    fn test_create_channel_connection_error() {
        let mut repo = MockChannelRepository::new();
        repo.simulate_failure();

        let new_channel = NewChannel {
            server_id: Uuid::new_v4(),
            name: "general".to_string(),
        };

        let result = repo.create(new_channel);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_id_connection_error() {
        let mut repo = MockChannelRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_id(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_server_connection_error() {
        let mut repo = MockChannelRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_server(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_update_channel_not_found() {
        let mut repo = MockChannelRepository::new();

        let changes = UpdateChannel {
            name: Some("New Name".to_string()),
        };

        let result = repo.update(Uuid::new_v4(), changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::NotFound));
    }

    #[test]
    fn test_update_channel_connection_error() {
        let mut repo = MockChannelRepository::new();

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            name: "Channel".to_string(),
        };
        let channel_id = channel.id;
        repo.add_channel(channel);

        repo.simulate_failure();

        let changes = UpdateChannel {
            name: Some("New Name".to_string()),
        };

        let result = repo.update(channel_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_delete_channel_delete_error() {
        let mut repo = MockChannelRepository::new();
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
    fn test_create_channel_same_name_different_servers() {
        let mut repo = MockChannelRepository::new();

        let server1 = Uuid::new_v4();
        let server2 = Uuid::new_v4();

        let channel1 = NewChannel {
            server_id: server1,
            name: "general".to_string(),
        };
        let channel2 = NewChannel {
            server_id: server2,
            name: "general".to_string(),
        };

        let result1 = repo.create(channel1);
        let result2 = repo.create(channel2);

        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[test]
    fn test_find_by_server_with_single_channel() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();

        repo.add_channel(Channel {
            id: Uuid::new_v4(),
            server_id,
            name: "general".to_string(),
        });

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_create_channel_with_special_characters() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();
        let new_channel = NewChannel {
            server_id,
            name: "🎮-gaming-lounge-™".to_string(),
        };

        let result = repo.create(new_channel);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "🎮-gaming-lounge-™");
    }

    #[test]
    fn test_create_channel_with_very_long_name() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();
        let long_name = "a".repeat(500);
        let new_channel = NewChannel {
            server_id,
            name: long_name.clone(),
        };

        let result = repo.create(new_channel);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, long_name);
    }

    #[test]
    fn test_find_by_server_with_many_channels() {
        let mut repo = MockChannelRepository::new();

        let server_id = Uuid::new_v4();

        for i in 0..20 {
            repo.add_channel(Channel {
                id: Uuid::new_v4(),
                server_id,
                name: format!("channel-{}", i),
            });
        }

        let result = repo.find_by_server(server_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 20);
    }

    #[test]
    fn test_update_channel_empty_string() {
        let mut repo = MockChannelRepository::new();

        let channel = Channel {
            id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            name: "Original".to_string(),
        };
        let channel_id = channel.id;
        repo.add_channel(channel);

        let changes = UpdateChannel {
            name: Some("".to_string()),
        };

        let result = repo.update(channel_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "");
    }
}