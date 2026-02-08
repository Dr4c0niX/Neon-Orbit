import axios from "axios"; // Axios pour passer automatiquement le token aux requêtes et gestion des erreurs

const api = axios.create({
  baseURL: process.env.NEXT_PUBLIC_API_URL,
});

// Ajoute automatiquement le token à chaque requête
api.interceptors.request.use((config) => {
  const token = localStorage.getItem('token');
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }
  return config;
});

export const authApi = {
  async register(payload) {
    const formData = new FormData();
    formData.append('username', payload.username);
    formData.append('email', payload.email);
    formData.append('password', payload.password);
    
    if (payload.avatar_url) {
      formData.append('file', payload.avatar_url);
    }

    if (payload.biography) {
      formData.append('biography', payload.biography);
    }

    const { data } = await api.post('/auth/signup', formData);
    return data;
  },

  async login(credentials) {
    const { data } = await api.post('/auth/login', credentials);
    return data;
  },

  async me() {
    const { data } = await api.get('/me');
    return data;
  },

  async getUserProfile(id) {
    const { data } = await api.get(`/users/${id}`);
    return data;
  },

  async logout() {
    await api.post('/auth/logout');
  },

  async updateProfile(payload) {
    const { data } = await api.patch('/users/profile', payload);
    return data;
  },

  async updateAvatar(file) {
    const formData = new FormData();
    formData.append('file', file);
    const { data } = await api.post('/users/avatar', formData);
    return data;
  },
};

export const serversApi = {
  async create(payload) {
    const formData = new FormData();
    formData.append('name', payload.name);
    if (payload.icon) {
      formData.append('file', payload.icon);
    }
    const { data } = await api.post('/servers', formData);
    return data;
  },

  async join(id) {
    const { data } = await api.post(`/servers/${id}/join`);
    return data;
  },

  async list() {
    const { data } = await api.get('/servers');
    return data.servers;
  },

  async get(id) {
    const { data } = await api.get(`/servers/${id}`);
    return data;
  },

  async update(id, payload) {
    if (payload.icon) {
        const formData = new FormData();
        formData.append('file', payload.icon);
        await api.put(`/servers/${id}/avatar`, formData);
    }
    
    if (payload.name) {
        await api.put(`/servers/${id}`, { name: payload.name });
    }
  },

  async delete(id) {
    await api.delete(`/servers/${id}`);
  }
};

export const channelsApi = {
    async list(serverId) {
        const { data } = await api.get(`/servers/${serverId}/channels`);
        return data; 
    },

    async get(channelId) {
        const { data } = await api.get(`/channels/${channelId}`);
        return data;
    },
    
    async create(serverId, name) {
        const { data } = await api.post(`/servers/${serverId}/channels`, { name });
        return data;
    },

    async update(channelId, name) {
        const { data } = await api.put(`/channels/${channelId}`, { name });
        return data;
    },

    async sendMessage(channelId, content) {
        const { data } = await api.post(`/channels/${channelId}/messages`, { content });
        return data;
    },

    async delete(channelId) {
        await api.delete(`/channels/${channelId}`);
    },

    async getMessages(channelId, { limit = 50, before = null } = {}) {
        const params = new URLSearchParams();
        params.append('limit', limit);
        if (before) {
            params.append('before', before);
        }
        const { data } = await api.get(`/channels/${channelId}/messages?${params.toString()}`);
        return data.messages;
    }
};

export const messagesApi = {
    async delete(messageId) {
        await api.delete(`/messages/${messageId}`);
    }
};

export const membersApi = {
    async list(serverId) {
        const { data } = await api.get(`/servers/${serverId}/members`);
        return data.members;
    },

    async updateRole(serverId, userId, role) {
        const { data } = await api.put(`/servers/${serverId}/members/${userId}`, { role });
        return data;
    },

    async kick(serverId, userId) {
        const { data } = await api.delete(`/servers/${serverId}/members/${userId}`);
        return data;
    },

    async leave(serverId) {
        const { data } = await api.delete(`/servers/${serverId}/leave`);
        return data;
    },

    async transferOwnership(serverId, newOwnerId) {
        const { data } = await api.post(`/servers/${serverId}/transfer`, { new_owner_id: newOwnerId });
        return data;
    }
};

export const linksApi = {
    async create(serverId) {
        const { data } = await api.post(`/servers/${serverId}/links`);
        return data.link;
    },

    async list(serverId) {
        const { data } = await api.get(`/servers/${serverId}/links`);
        return data;
    },

    async getCode(linkId) {
        const { data } = await api.get(`/links/${linkId}/code`);
        return data.code;
    },

    async delete(linkId) {
        await api.delete(`/links/${linkId}`);
    },

    async regenerate(linkId) {
        const { data } = await api.patch(`/links/${linkId}`);
        return data.link;
    },

    async joinWithCode(code) {
        const { data } = await api.post('/links/join', { code });
        return data;
    }
};