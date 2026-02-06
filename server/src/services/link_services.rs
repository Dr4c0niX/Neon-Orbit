use uuid::Uuid;
use rand::Rng;

use crate::models::link::{Link, NewLink, UpdateLink};
use crate::models::member::NewMember;
use crate::repositories::traits::{LinkRepository, MemberRepository, ServerRepository, DbError};

#[derive(Debug)]
pub enum LinkServiceError {
    ConnectionError(String),
    DatabaseError(String),
    NotFound,
    AlreadyExists,
    Unauthorized,
    NotMember,
    ServerNotFound,
}

impl From<DbError> for LinkServiceError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound => LinkServiceError::NotFound,
            DbError::AlreadyExists => LinkServiceError::AlreadyExists,
            DbError::ConnectionError(s) => LinkServiceError::ConnectionError(s),
            _ => LinkServiceError::DatabaseError(format!("{:?}", e)),
        }
    }
}

/// Génère un code d'invitation aléatoire (ex: "A3F7K2P9")
fn generate_invite_code() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // Sans I, O, 0, 1 pour éviter confusion
    let mut rng = rand::thread_rng();
    (0..8)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub struct LinkService<'a, L: LinkRepository, M: MemberRepository, S: ServerRepository> {
    link_repo: &'a mut L,
    member_repo: &'a mut M,
    server_repo: &'a mut S,
}

impl<'a, L: LinkRepository, M: MemberRepository, S: ServerRepository> LinkService<'a, L, M, S> {
    pub fn new(link_repo: &'a mut L, member_repo: &'a mut M, server_repo: &'a mut S) -> Self {
        Self { link_repo, member_repo, server_repo }
    }

    /// Crée un lien d'invitation (réservé aux admins et owners)
    pub fn create_link(&mut self, server_id: Uuid, user_id: Uuid) 
        -> Result<Link, LinkServiceError> 
    {
        // 1. Vérifier que l'utilisateur est membre du serveur
        let member = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotMember)?;

        // 2. Vérifier que l'utilisateur est admin (role 1) ou owner (role 2)
        if member.role < 1 {
            return Err(LinkServiceError::Unauthorized);
        }

        // 3. Générer un code unique
        let code = loop {
            let candidate = generate_invite_code();
            // Vérifier que le code n'existe pas déjà
            if self.link_repo.find_by_code(&candidate)?.is_none() {
                break candidate;
            }
        };

        // 4. Créer le lien
        let new_link = NewLink {
            server_id,
            code,
        };

        self.link_repo.create(new_link).map_err(|e| e.into())
    }

    /// Rejoint un serveur via un code d'invitation
    pub fn join_with_code(&mut self, code: &str, user_id: Uuid) 
        -> Result<Uuid, LinkServiceError> 
    {
        // 1. Trouver le lien par code
        let link = self.link_repo
            .find_by_code(code)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotFound)?;

        // 2. Vérifier que le serveur existe
        let _server = self.server_repo
            .find_by_id(link.server_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::ServerNotFound)?;

        // 3. Vérifier que l'utilisateur n'est pas déjà membre
        if let Some(_) = self.member_repo
            .find_by_server_and_user(link.server_id, user_id)
            .map_err(|e| LinkServiceError::from(e))? 
        {
            return Err(LinkServiceError::AlreadyExists);
        }

        // 4. Ajouter l'utilisateur comme membre 
        let new_member = NewMember {
            server_id: link.server_id,
            user_id,
            role: 0,
            joined_date: chrono::Utc::now(),
        };

        self.member_repo
            .create(new_member)
            .map_err(|e| LinkServiceError::from(e))?;

        // 5. Retourner l'ID du serveur
        Ok(link.server_id)
    }

    /// Liste tous les liens d'un serveur
    pub fn get_links_by_server(&mut self, server_id: Uuid, user_id: Uuid) 
        -> Result<Vec<Link>, LinkServiceError> 
    {
        // Vérifier que l'utilisateur est membre
        let member = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotMember)?;

        // Seuls admins et owners peuvent voir les liens
        if member.role < 1 {
            return Err(LinkServiceError::Unauthorized);
        }

        self.link_repo.find_by_server(server_id).map_err(|e| e.into())
    }

    /// Récupère un lien par son ID
    pub fn get_link_by_id(&mut self, link_id: Uuid, user_id: Uuid) 
        -> Result<Option<Link>, LinkServiceError> 
    {
        let link = self.link_repo.find_by_id(link_id)?;
        
        if let Some(ref l) = link {
            // Vérifier que l'utilisateur est membre du serveur
            let member = self.member_repo
                .find_by_server_and_user(l.server_id, user_id)
                .map_err(|e| LinkServiceError::from(e))?
                .ok_or(LinkServiceError::NotMember)?;

            // Seuls admins et owners peuvent voir les liens
            if member.role < 1 {
                return Err(LinkServiceError::Unauthorized);
            }
        }

        Ok(link)
    }

    /// Met à jour un lien (régénère le code)
    pub fn update_link(&mut self, link_id: Uuid, user_id: Uuid) 
        -> Result<Link, LinkServiceError> 
    {
        // 1. Récupérer le lien existant
        let link = self.link_repo
            .find_by_id(link_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotFound)?;

        // 2. Vérifier les permissions
        let member = self.member_repo
            .find_by_server_and_user(link.server_id, user_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotMember)?;

        if member.role < 1 {
            return Err(LinkServiceError::Unauthorized);
        }

        // 3. Générer un nouveau code unique
        let new_code = loop {
            let candidate = generate_invite_code();
            if self.link_repo.find_by_code(&candidate)?.is_none() {
                break candidate;
            }
        };

        // 4. Mettre à jour
        let changes = UpdateLink {
            code: Some(new_code),
        };

        self.link_repo.update(link_id, changes).map_err(|e| e.into())
    }

    /// Supprime un lien
    pub fn delete_link(&mut self, link_id: Uuid, user_id: Uuid) 
        -> Result<bool, LinkServiceError> 
    {
        // 1. Récupérer le lien existant
        let link = self.link_repo
            .find_by_id(link_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotFound)?;

        // 2. Vérifier les permissions
        let member = self.member_repo
            .find_by_server_and_user(link.server_id, user_id)
            .map_err(|e| LinkServiceError::from(e))?
            .ok_or(LinkServiceError::NotMember)?;

        if member.role < 1 {
            return Err(LinkServiceError::Unauthorized);
        }

        // 3. Supprimer
        self.link_repo.delete(link_id).map_err(|e| e.into())
    }
}