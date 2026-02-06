use uuid::Uuid;
use chrono::Utc;

use crate::models::server::{Server, NewServer, UpdateServer};
use crate::models::member::{Member, NewMember, UpdateMember};
use crate::repositories::traits::{ServerRepository, MemberRepository, DbError};
use crate::services::traits::{
    ServerService, ServerError, 
    CreateServerRequest, UpdateServerRequest, UpdateMemberRoleRequest
};

/// Rôles des membres
pub const ROLE_MEMBER: i32 = 0;
pub const ROLE_ADMIN: i32 = 1;
pub const ROLE_OWNER: i32 = 2;

pub struct ServerServiceImpl<'a, S: ServerRepository, M: MemberRepository> {
    server_repo: &'a mut S,
    member_repo: &'a mut M,
}

impl<'a, S: ServerRepository, M: MemberRepository> ServerServiceImpl<'a, S, M> {
    pub fn new(server_repo: &'a mut S, member_repo: &'a mut M) -> Self {
        Self { server_repo, member_repo }
    }
}

impl<'a, S, M> ServerService for ServerServiceImpl<'a, S, M>
where
    S: ServerRepository,
    M: MemberRepository,
{
    fn create_server(&mut self, owner_id: Uuid, request: CreateServerRequest) -> Result<Server, ServerError> {
        // 1. Créer le serveur
        let new_server = NewServer {
            name: request.name,
            icon_url: request.icon_url,
            owner_id,
        };

        let server = self.server_repo
            .create(new_server)
            .map_err(|e| match e {
                DbError::AlreadyExists => ServerError::AlreadyExists,
                _ => ServerError::DatabaseError(format!("{:?}", e)),
            })?;

        // 2. Ajouter l'owner comme membre avec le rôle OWNER
        let new_member = NewMember {
            server_id: server.id,
            user_id: owner_id,
            role: ROLE_OWNER,
            joined_date: Utc::now(),
        };

        self.member_repo
            .create(new_member)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        Ok(server)
    }

    fn list_user_servers(&mut self, user_id: Uuid) -> Result<Vec<Server>, ServerError> {
        // 1. Récupérer tous les server_ids dont l'utilisateur est membre
        let server_ids = self.member_repo
            .find_servers_by_user(user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        // 2. Récupérer les serveurs correspondants
        let mut servers = Vec::new();
        for server_id in server_ids {
            if let Some(server) = self.server_repo
                .find_by_id(server_id)
                .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))? 
            {
                servers.push(server);
            }
        }

        Ok(servers)
    }

    fn get_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Server, ServerError> {
        // 1. Vérifier que l'utilisateur est membre
        let member = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        if member.is_none() {
            return Err(ServerError::NotMember);
        }

        // 2. Récupérer le serveur
        self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)
    }

    fn update_server(&mut self, server_id: Uuid, owner_id: Uuid, request: UpdateServerRequest) -> Result<Server, ServerError> {
        // 1. Vérifier que le serveur existe et que l'utilisateur est owner
        let server = self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)?;

        if server.owner_id != owner_id {
            return Err(ServerError::Unauthorized);
        }

        // 2. Mettre à jour
        let changes = UpdateServer {
            name: request.name,
            icon_url: request.icon_url,
        };

        self.server_repo
            .update(server_id, changes)
            .map_err(|e| match e {
                DbError::NotFound => ServerError::NotFound,
                _ => ServerError::DatabaseError(format!("{:?}", e)),
            })
    }

    fn delete_server(&mut self, server_id: Uuid, owner_id: Uuid) -> Result<(), ServerError> {
        // 1. Vérifier que le serveur existe et que l'utilisateur est owner
        let server = self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)?;

        if server.owner_id != owner_id {
            return Err(ServerError::Unauthorized);
        }

        // 2. Supprimer le serveur (les membres seront supprimés en cascade si configuré en DB)
        self.server_repo
            .delete(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        Ok(())
    }

    fn join_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Member, ServerError> {
        // 1. Vérifier que le serveur existe
        let _server = self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)?;

        // 2. Vérifier que l'utilisateur n'est pas déjà membre
        let existing = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        if existing.is_some() {
            return Err(ServerError::AlreadyMember);
        }

        // 3. Ajouter comme membre
        let new_member = NewMember {
            server_id,
            user_id,
            role: ROLE_MEMBER,
            joined_date: Utc::now(),
        };

        self.member_repo
            .create(new_member)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))
    }

    fn leave_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<(), ServerError> {
        // 1. Vérifier que le serveur existe
        let server = self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)?;

        // 2. L'owner ne peut pas quitter son propre serveur
        if server.owner_id == user_id {
            return Err(ServerError::CannotLeaveAsOwner);
        }

        // 3. Vérifier que l'utilisateur est membre
        let member = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        if member.is_none() {
            return Err(ServerError::NotMember);
        }

        // 4. Supprimer le membre
        self.member_repo
            .delete(server_id, user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        Ok(())
    }

    fn list_members(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Vec<Member>, ServerError> {
        // 1. Vérifier que l'utilisateur est membre
        let member = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        if member.is_none() {
            return Err(ServerError::NotMember);
        }

        // 2. Lister les membres
        self.member_repo
            .find_by_server(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))
    }

    fn update_member_role(&mut self, server_id: Uuid, owner_id: Uuid, target_user_id: Uuid, request: UpdateMemberRoleRequest) -> Result<Member, ServerError> {
        // 1. Vérifier que le serveur existe et que l'utilisateur est owner
        let server = self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)?;

        if server.owner_id != owner_id {
            return Err(ServerError::Unauthorized);
        }

        // 2. Vérifier que le target est membre
        let member = self.member_repo
            .find_by_server_and_user(server_id, target_user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        if member.is_none() {
            return Err(ServerError::NotMember);
        }

        // 3. Mettre à jour le rôle
        let changes = UpdateMember {
            role: Some(request.role),
        };

        self.member_repo
            .update_role(server_id, target_user_id, changes)
            .map_err(|e| match e {
                DbError::NotFound => ServerError::NotMember,
                _ => ServerError::DatabaseError(format!("{:?}", e)),
            })
    }

    fn kick_member(&mut self, server_id: Uuid, actor_id: Uuid, target_user_id: Uuid) -> Result<(), ServerError> {
        if actor_id == target_user_id {
            return Err(ServerError::Unauthorized);
        }
        
        // 1. Récupérer l'acteur (celui qui kick)
        let actor_member = self.member_repo.find_by_server_and_user(server_id, actor_id)
            .map_err(|_| ServerError::NotMember)?
            .ok_or(ServerError::NotMember)?;

        // 2. Récupérer la cible (celui qui est kické)
        let target_member = self.member_repo.find_by_server_and_user(server_id, target_user_id)
            .map_err(|_| ServerError::NotFound)?
            .ok_or(ServerError::NotFound)?;

        // 3. Vérifier les rôles (hiérarchie)
        // Il faut être au moins Admin (1) ou Owner (2) pour kicker
        if actor_member.role < 1 {
           return Err(ServerError::Unauthorized);
        }
        
        // Un membre ne peut pas kicker quelqu'un de rôle supérieur ou égal
        if actor_member.role <= target_member.role {
            return Err(ServerError::Unauthorized);
        }

        // 4. Exécuter la suppression
        self.member_repo.delete(server_id, target_user_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        Ok(())
    }

    fn transfer_ownership(&mut self, server_id: Uuid, current_owner_id: Uuid, new_owner_id: Uuid) -> Result<Server, ServerError> {
        // 1. Vérifier que le serveur existe et que l'utilisateur est owner
        let server = self.server_repo
            .find_by_id(server_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotFound)?;

        if server.owner_id != current_owner_id {
            return Err(ServerError::Unauthorized);
        }

        // 2. Vérifier que le nouveau owner est membre du serveur
        let _new_owner_member = self.member_repo
            .find_by_server_and_user(server_id, new_owner_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?
            .ok_or(ServerError::NotMember)?;

        // 3. Mettre à jour le owner_id du serveur
        use crate::models::server::UpdateServer;
        let _changes = UpdateServer {
            name: None,
            icon_url: None,
        };
        
        // 4. Mettre à jour les rôles : ancien owner devient admin, nouveau owner devient owner
        let old_owner_changes = UpdateMember {
            role: Some(ROLE_ADMIN),
        };
        
        self.member_repo
            .update_role(server_id, current_owner_id, old_owner_changes)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        let new_owner_changes = UpdateMember {
            role: Some(ROLE_OWNER),
        };
        
        self.member_repo
            .update_role(server_id, new_owner_id, new_owner_changes)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))?;

        // 5. Mettre à jour le serveur avec le nouveau owner_id
        // Nous devons ajouter une méthode au repository pour cela
        self.server_repo
            .update_owner(server_id, new_owner_id)
            .map_err(|e| ServerError::DatabaseError(format!("{:?}", e)))
    }
} // Fin de "impl ServerService for..."