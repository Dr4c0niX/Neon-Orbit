use uuid::Uuid;

use crate::models::channel::{Channel, NewChannel, UpdateChannel};
use crate::models::member::{Member};
use crate::repositories::traits::{ChannelRepository, MemberRepository};
use crate::services::traits::{
    ChannelService, ChannelError,
    CreateChannelRequest, UpdateChannelRequest
};
use crate::services::server_services::{ROLE_ADMIN, ROLE_OWNER};

pub struct ChannelServiceImpl<'a, C: ChannelRepository, M: MemberRepository> {
    channel_repo: &'a mut C,
    member_repo: &'a mut M,
}

impl<'a, C: ChannelRepository, M: MemberRepository> ChannelServiceImpl<'a, C, M> {
    pub fn new(channel_repo: &'a mut C, member_repo: &'a mut M) -> Self {
        Self { channel_repo, member_repo }
    }

    fn check_member_permissions(&mut self, user_id: Uuid, server_id: Uuid) -> Result<Member, ChannelError> {
        let member = self.member_repo
            .find_by_server_and_user(server_id, user_id)
            .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))?;

        match member {
            Some(m) => Ok(m),
            None => Err(ChannelError::Unauthorized), 
        }
    }

    fn check_admin_permissions(&mut self, user_id: Uuid, server_id: Uuid) -> Result<(), ChannelError> {
        let member = self.check_member_permissions(user_id, server_id)?;
        if member.role != ROLE_ADMIN && member.role != ROLE_OWNER {
            return Err(ChannelError::Unauthorized);
        }
        Ok(())
    }
}

impl<'a, C: ChannelRepository, M: MemberRepository> ChannelService for ChannelServiceImpl<'a, C, M> {
    fn create_channel(&mut self, user_id: Uuid, server_id: Uuid, request: CreateChannelRequest) -> Result<Channel, ChannelError> {
        self.check_admin_permissions(user_id, server_id)?;

        let new_channel = NewChannel {
            server_id,
            name: request.name,
        };

        self.channel_repo
            .create(new_channel)
            .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))
    }

    fn list_server_channels(&mut self, user_id: Uuid, server_id: Uuid) -> Result<Vec<Channel>, ChannelError> {
        self.check_member_permissions(user_id, server_id)?;

        self.channel_repo
            .find_by_server(server_id)
            .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))
    }

    fn get_channel(&mut self, user_id: Uuid, channel_id: Uuid) -> Result<Channel, ChannelError> {
        let channel = self.channel_repo.find_by_id(channel_id)
             .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))?;
        
        if let Some(c) = channel {
             self.check_member_permissions(user_id, c.server_id)?;
             Ok(c)
        } else {
            Err(ChannelError::NotFound)
        }
    }

    fn update_channel(&mut self, user_id: Uuid, channel_id: Uuid, request: UpdateChannelRequest) -> Result<Channel, ChannelError> {
        let channel = self.channel_repo.find_by_id(channel_id)
             .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))?;
        
        let existing = channel.ok_or(ChannelError::NotFound)?;
        
        self.check_admin_permissions(user_id, existing.server_id)?;

        let changes = UpdateChannel {
            name: request.name,
        };

        self.channel_repo
            .update(channel_id, changes)
            .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))
    }

    fn delete_channel(&mut self, user_id: Uuid, channel_id: Uuid) -> Result<(), ChannelError> {
        let channel = self.channel_repo.find_by_id(channel_id)
             .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))?;
        
        let existing = channel.ok_or(ChannelError::NotFound)?;
        
        self.check_admin_permissions(user_id, existing.server_id)?;

        self.channel_repo
            .delete(channel_id)
            .map_err(|e| ChannelError::DatabaseError(format!("{:?}", e)))?;
        
        Ok(())
    }
}