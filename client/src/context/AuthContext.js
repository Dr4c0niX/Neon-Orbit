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

  const register = async (email, username, password, avatar_url) => {
    await authApi.register({ email, username, password, avatar_url });
    return login(email, password);
  };

  const logout = async () => {
    const token = localStorage.getItem('token');
    if (token) await authApi.logout(token);
    localStorage.removeItem('token');
    setUser(null);
  };

  return (
    <AuthContext.Provider value={{ user, loading, login, register, logout }}>
      {children}
    </AuthContext.Provider>
  );
}

export const useAuth = () => useContext(AuthContext);