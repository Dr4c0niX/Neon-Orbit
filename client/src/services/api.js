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

  async logout() {
    await api.post('/auth/logout');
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

  async list() {
    const { data } = await api.get('/servers');
    return data.servers;
  }
};
