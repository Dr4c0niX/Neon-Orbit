'use client';

import { createContext, useContext, useState, useEffect } from 'react';
import { authApi } from '@/services/api';

const AuthContext = createContext(null);

export function AuthProvider({ children }) {
  const [user, setUser] = useState(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const token = localStorage.getItem('token');
    if (token) {
      authApi.me(token)
        .then(setUser)
        .catch(() => localStorage.removeItem('token'))
        .finally(() => setLoading(false));
    } else {
      setLoading(false);
    }
  }, []);

  const login = async (email, password) => {
    const { token } = await authApi.login({ email, password });
    localStorage.setItem('token', token);
    const userData = await authApi.me(token);
    setUser(userData);
    return userData;
  };

  const register = async (email, username, password, avatar_url, biography) => {
    await authApi.register({ email, username, password, avatar_url, biography });
    return login(email, password);
  };

  const logout = async () => {
    const token = localStorage.getItem('token');
    if (token) await authApi.logout(token);
    localStorage.removeItem('token');
    setUser(null);
  };

  const updateProfile = async (profileData) => {
    const updatedUser = await authApi.updateProfile(profileData);
    setUser(updatedUser.user);
    return updatedUser;
  };

  const updateAvatar = async (file) => {
    const result = await authApi.updateAvatar(file);
    const userData = await authApi.me();
    setUser(userData);
    return result;
  };

  return (
    <AuthContext.Provider value={{ user, loading, login, register, logout, updateProfile, updateAvatar }}>
      {children}
    </AuthContext.Provider>
  );
}

export const useAuth = () => useContext(AuthContext);