'use client';

import { createContext, useContext, useEffect, useState, useCallback } from 'react';
import { useParams, useRouter, usePathname } from 'next/navigation';
import { AnimatePresence } from 'framer-motion';
import { serversApi, channelsApi, membersApi } from '@/services/api';
import { useAuth } from '@/context/AuthContext';
import ServerSidebar from '@/components/server/ServerSidebar';
import MembersSidebar from '@/components/server/MembersSidebar';
import ServerSettings from '@/components/server/settings/ServerSettings';
import AccessDenied from '@/components/AccessDenied';

const ServerContext = createContext(null);
export const useServer = () => useContext(ServerContext);

export default function ServerLayout({ children }) {
  const { id } = useParams();
  const router = useRouter();
  const pathname = usePathname();
  const { user } = useAuth();

  const [server, setServer] = useState(null);
  const [channels, setChannels] = useState([]);
  const [members, setMembers] = useState([]);
  const [userRole, setUserRole] = useState(0);
  const [loading, setLoading] = useState(true);
  const [accessDenied, setAccessDenied] = useState(false);
  const [notFound, setNotFound] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [leftSidebarOpen, setLeftSidebarOpen] = useState(false);
  const [rightSidebarOpen, setRightSidebarOpen] = useState(false);

  const fetchServerData = useCallback(async () => {
    if (!id || !user) return;
    try {
      const serverData = await serversApi.get(id);
      setServer(serverData);
    } catch (error) {
      console.error("Erreur refresh serveur", error);
    }
  }, [id, user]);

  const fetchChannels = useCallback(async () => {
    if (!id) return;
    try {
      const data = await channelsApi.list(id);
      setChannels(data || []);
      return data || [];
    } catch (error) {
      console.error("Erreur refresh channels", error);
      return [];
    }
  }, [id]);

  const fetchMembers = useCallback(async () => {
    if (!id) return;
    try {
      const membersData = await membersApi.list(id);
      setMembers(membersData || []);

      const currentMember = membersData?.find(m => m.user_id === user?.id);
      if (currentMember) {
        setUserRole(currentMember.role);
      }
    } catch (error) {
      console.error("Erreur refresh membres", error);
    }
  }, [id, user]);

  useEffect(() => {
    const fetchData = async () => {
      if (!id || !user) return;
      try {
        setLoading(true);
        const serverData = await serversApi.get(id);

        const [channelsData, membersData] = await Promise.all([
          channelsApi.list(id),
          membersApi.list(id),
        ]);

        setServer(serverData);
        setChannels(channelsData || []);
        setMembers(membersData || []);

        const currentMember = membersData?.find(m => m.user_id === user.id);
        if (currentMember) {
          setUserRole(currentMember.role);
        }
      } catch (error) {
        console.error("Erreur chargement serveur:", error);
        if (error.response) {
          if (error.response.status === 403 || error.response.status === 401) {
            setAccessDenied(true);
          } else if (error.response.status === 404) {
            setNotFound(true);
          } else {
            router.push('/home');
          }
        }
      } finally {
        setLoading(false);
      }
    };

    fetchData();
  }, [id, user, router]);

  const handleChannelSelect = useCallback((channel) => {
    router.push(`/server/${id}/${channel.id}`);
  }, [id, router]);

  const handleServerUpdate = useCallback(() => {
    fetchServerData();
  }, [fetchServerData]);

  const handleMembersUpdate = useCallback(() => {
    fetchMembers();
    fetchServerData();
  }, [fetchMembers, fetchServerData]);

  const activeChannelId = (() => {
    const parts = pathname.split('/'); // pathname = /server/{id}/{channelId}
    return parts.length >= 4 ? parts[3] : null;
  })();

  if (loading) {
    return (
      <div className="w-full h-full flex items-center justify-center bg-black/50">
        <div className="w-12 h-12 border-4 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin"></div>
      </div>
    );
  }

  if (accessDenied) {
    return <AccessDenied />;
  }

  if (notFound) {
    return (
      <div className="w-full h-full flex items-center justify-center flex-col text-white/50 gap-4">
        <h1 className="text-2xl font-bold">404 - Planète introuvable</h1>
        <button onClick={() => router.push('/home')} className="text-cyan-400 underline">Retour</button>
      </div>
    );
  }

  return (
    <ServerContext.Provider value={{ 
      server, channels, members, userRole, 
      fetchChannels, fetchMembers, fetchServerData, 
      handleServerUpdate, handleMembersUpdate,
      leftSidebarOpen, setLeftSidebarOpen,
      rightSidebarOpen, setRightSidebarOpen 
    }}>
      <div className="w-full h-full flex overflow-hidden relative">
        {/* fond noir quand une sidebar est ouverte sur mobile */}
        {(leftSidebarOpen || rightSidebarOpen) && (
          <div 
            className="fixed inset-0 bg-black/60 z-30 md:hidden backdrop-blur-sm"
            onClick={() => { setLeftSidebarOpen(false); setRightSidebarOpen(false); }}
          />
        )}

        <div className={`
          fixed inset-y-0 left-0 z-40 transform transition-transform duration-300 md:relative md:translate-x-0
          ${leftSidebarOpen ? 'translate-x-0' : '-translate-x-full'}
        `}>
          <ServerSidebar
            server={server}
            channels={channels}
            activeChannelId={activeChannelId}
            onChannelSelect={(c) => { handleChannelSelect(c); setLeftSidebarOpen(false); }}
            userRole={userRole}
            onChannelCreated={fetchChannels}
            onOpenSettings={() => setShowSettings(true)}
          />
        </div>

        <main className="flex-1 flex flex-col relative z-10 min-w-0">
          {children}
        </main>

        <div className={`
          fixed inset-y-0 right-0 z-40 transform transition-transform duration-300 md:relative md:translate-x-0
          ${rightSidebarOpen ? 'translate-x-0' : 'translate-x-full'}
        `}>
          <MembersSidebar
            serverId={id}
            userRole={userRole}
            members={members}
            onMembersUpdate={handleMembersUpdate}
          />
        </div>

        <AnimatePresence>
          {showSettings && (
            <ServerSettings
              server={server}
              serverId={id}
              userRole={userRole}
              members={members}
              currentUserId={user?.id}
              onServerUpdate={handleServerUpdate}
              onMembersUpdate={handleMembersUpdate}
              onClose={() => setShowSettings(false)}
            />
          )}
        </AnimatePresence>
      </div>
    </ServerContext.Provider>
  );
}