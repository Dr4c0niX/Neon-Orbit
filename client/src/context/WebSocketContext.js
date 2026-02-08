'use client';

import { createContext, useContext, useState, useEffect, useRef, useCallback } from 'react';
import { useAuth } from '@/context/AuthContext';

const WebSocketContext = createContext(null);

export function WebSocketProvider({ children }) {
  const { user } = useAuth();
  const wsRef = useRef(null);
  const reconnectTimeoutRef = useRef(null);

  const [onlineUsers, setOnlineUsers] = useState({});
  const [isConnected, setIsConnected] = useState(false);
  const [isAuthenticated, setIsAuthenticated] = useState(false);
  const listenersRef = useRef([]);

  const addListener = useCallback((callback) => {
    listenersRef.current.push(callback);
    return () => {
      listenersRef.current = listenersRef.current.filter(cb => cb !== callback);
    };
  }, []);

  const sendMessage = useCallback((message) => {
    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify(message));
    }
  }, []);

  const connect = useCallback(() => {
    const token = localStorage.getItem('token');
    if (!token || !user) return;

    if (wsRef.current) {
      wsRef.current.close();
    }

    const wsUrl = process.env.NEXT_PUBLIC_WS_URL;
    const ws = new WebSocket(wsUrl);
    wsRef.current = ws;

    ws.onopen = () => {
      setIsConnected(true);
      ws.send(JSON.stringify({ type: 'authenticate', token }));
    };

    ws.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data);
        handleServerMessage(msg);
        listenersRef.current.forEach(cb => cb(msg));
      } catch (e) {
        console.error('WebSocket parse error:', e);
      }
    };

    ws.onclose = () => {
      setIsConnected(false);
      setIsAuthenticated(false);
      reconnectTimeoutRef.current = setTimeout(() => {
        if (user && localStorage.getItem('token')) {
          connect();
        }
      }, 3000);
    };

    ws.onerror = (error) => {
      console.error('WebSocket error:', error);
    };
  }, [user?.id]);

  const handleServerMessage = useCallback((msg) => {
    switch (msg.type) {
      case 'authenticated':
        setIsAuthenticated(true);
        break;

      case 'presence_list':
        setOnlineUsers(prev => {
          const next = { ...prev };
          next[msg.server_id] = new Set(msg.users.map(u => u.user_id));
          return next;
        });
        break;

      case 'user_online':
        setOnlineUsers(prev => {
          const next = { ...prev };
          const serverSet = new Set(prev[msg.server_id] || []);
          serverSet.add(msg.user_id);
          next[msg.server_id] = serverSet;
          return next;
        });
        break;

      case 'user_offline':
        setOnlineUsers(prev => {
          const next = { ...prev };
          const serverSet = new Set(prev[msg.server_id] || []);
          serverSet.delete(msg.user_id);
          next[msg.server_id] = serverSet;
          return next;
        });
        break;

      case 'auth_error':
        console.error('WebSocket auth error:', msg.reason);
        setIsAuthenticated(false);
        break;

      default:
        break;
    }
  }, []);

  const isUserOnline = useCallback((serverId, userId) => {
    const serverSet = onlineUsers[serverId];
    return serverSet ? serverSet.has(userId) : false;
  }, [onlineUsers]);

  const getOnlineUsersForServer = useCallback((serverId) => {
    const serverSet = onlineUsers[serverId];
    return serverSet ? [...serverSet] : [];
  }, [onlineUsers]);

  const reconnect = useCallback(() => {
    if (wsRef.current) {
        wsRef.current.close();
    }
    setTimeout(() => connect(), 100); 
  }, [connect]);

  useEffect(() => {
    if (user) {
      connect();
    }
    return () => {
      if (wsRef.current) {
        wsRef.current.close();
      }
    };
  }, [user?.id, connect]);

  // Ping pour maintenir la connexion car sinon on est deconncté
  useEffect(() => {
    if (!isAuthenticated) return;

    const interval = setInterval(() => {
      sendMessage({ type: 'ping' });
    }, 30000);

    return () => clearInterval(interval);
  }, [isAuthenticated, sendMessage]);

  return (
    <WebSocketContext.Provider value={{
      isConnected,
      isAuthenticated,
      onlineUsers,
      isUserOnline,
      getOnlineUsersForServer,
      sendMessage,
      addListener,
      reconnect
    }}>
      {children}
    </WebSocketContext.Provider>
  );
}

export const useWebSocket = () => useContext(WebSocketContext);