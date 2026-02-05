use crate::models::member::{Member, NewMember, UpdateMember};
use crate::repositories::traits::{MemberRepository, DbError};
use crate::services::member_services::{MemberService, MemberServiceError};
use uuid::Uuid;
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
        if self.members.contains_key(&(new_member.server_id, new_member.user_id)) {
            return Err(DbError::AlreadyExists);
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

    fn find_by_server_and_user(&mut self, server_id: Uuid, user_id: Uuid) 
        -> Result<Option<Member>, DbError> 
    {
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

    fn update_role(&mut self, server_id: Uuid, user_id: Uuid, changes: UpdateMember) 
        -> Result<Member, DbError> 
    {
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
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.members.remove(&(server_id, user_id)).is_some())
    }
}

#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_join_server_success() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let result = service.join_server(server_id, user_id, 0);

        assert!(result.is_ok());
        let member = result.unwrap();
        assert_eq!(member.server_id, server_id);
        assert_eq!(member.user_id, user_id);
        assert_eq!(member.role, 0);
    }

    #[test]
    fn test_join_server_with_different_roles() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        
        // Membre normal (role 0)
        let user1 = Uuid::new_v4();
        let member1 = service.join_server(server_id, user1, 0).unwrap();
        assert_eq!(member1.role, 0);

        // Admin (role 1)
        let user2 = Uuid::new_v4();
        let member2 = service.join_server(server_id, user2, 1).unwrap();
        assert_eq!(member2.role, 1);

        // Owner (role 2)
        let user3 = Uuid::new_v4();
        let member3 = service.join_server(server_id, user3, 2).unwrap();
        assert_eq!(member3.role, 2);
    }

    #[test]
    fn test_leave_server_success() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // D'abord rejoindre
        service.join_server(server_id, user_id, 0).unwrap();

        // Puis quitter
        let result = service.leave_server(server_id, user_id);

        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_list_server_members_success() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user1 = Uuid::new_v4();
        let user2 = Uuid::new_v4();
        let user3 = Uuid::new_v4();

        // Ajoute plusieurs membres
        service.join_server(server_id, user1, 0).unwrap();
        service.join_server(server_id, user2, 1).unwrap();
        service.join_server(server_id, user3, 2).unwrap();

        let result = service.list_server_members(server_id);

        assert!(result.is_ok());
        let members = result.unwrap();
        assert_eq!(members.len(), 3);
    }

    #[test]
    fn test_update_member_role_success() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Crée un membre avec role 0
        service.join_server(server_id, user_id, 0).unwrap();

        // Met à jour le rôle
        let changes = UpdateMember { role: Some(1) };
        let result = service.update_member_role(server_id, user_id, changes);

        assert!(result.is_ok());
        let updated_member = result.unwrap();
        assert_eq!(updated_member.role, 1);
    }
}

#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_join_server_database_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let result = service.join_server(server_id, user_id, 0);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), MemberServiceError::ConnectionError(_)));
    }

    #[test]
    fn test_leave_server_not_member() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Tente de quitter sans avoir rejoint
        let result = service.leave_server(server_id, user_id);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
    }

    #[test]
    fn test_list_members_database_error() {
        let mut repo = MockMemberRepository::new();
        repo.simulate_failure();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.list_server_members(server_id);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), MemberServiceError::ConnectionError(_)));
    }

    #[test]
    fn test_update_role_member_not_found() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let changes = UpdateMember { role: Some(1) };
        let result = service.update_member_role(server_id, user_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), MemberServiceError::NotFound));
    }

    #[test]
    fn test_update_role_database_error() {
        let mut repo = MockMemberRepository::new();

        //Créer le membre
        let (server_id, user_id) = {
            let mut service = MemberService::new(&mut repo);
            let server_id = Uuid::new_v4();
            let user_id = Uuid::new_v4();
            service.join_server(server_id, user_id, 0).unwrap();
            (server_id, user_id)
        };

        // Simuler l'échec
        repo.simulate_failure();

        // Tester l'erreur
        let mut service = MemberService::new(&mut repo);
        let changes = UpdateMember { role: Some(1) };
        let result = service.update_member_role(server_id, user_id, changes);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), MemberServiceError::ConnectionError(_)));
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_list_members_empty_server() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();

        let result = service.list_server_members(server_id);

        assert!(result.is_ok());
        let members = result.unwrap();
        assert_eq!(members.len(), 0);
    }

    #[test]
    fn test_multiple_servers_same_user() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let user_id = Uuid::new_v4();
        let server1 = Uuid::new_v4();
        let server2 = Uuid::new_v4();
        let server3 = Uuid::new_v4();

        // Même utilisateur rejoint 3 serveurs
        service.join_server(server1, user_id, 0).unwrap();
        service.join_server(server2, user_id, 1).unwrap();
        service.join_server(server3, user_id, 2).unwrap();

        // Vérifie chaque serveur
        let members1 = service.list_server_members(server1).unwrap();
        let members2 = service.list_server_members(server2).unwrap();
        let members3 = service.list_server_members(server3).unwrap();

        assert_eq!(members1.len(), 1);
        assert_eq!(members2.len(), 1);
        assert_eq!(members3.len(), 1);
    }

    #[test]
    fn test_update_role_to_same_value() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Crée avec role 1
        service.join_server(server_id, user_id, 1).unwrap();

        // Met à jour avec le même role
        let changes = UpdateMember { role: Some(1) };
        let result = service.update_member_role(server_id, user_id, changes);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, 1);
    }

    #[test]
    fn test_leave_and_rejoin_server() {
        let mut repo = MockMemberRepository::new();
        let mut service = MemberService::new(&mut repo);

        let server_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        // Rejoint
        service.join_server(server_id, user_id, 0).unwrap();

        // Quitte
        service.leave_server(server_id, user_id).unwrap();

        // Rejoint à nouveau
        let result = service.join_server(server_id, user_id, 1);

        assert!(result.is_ok());
        let member = result.unwrap();
        assert_eq!(member.role, 1); // Nouveau rôle
    }
}