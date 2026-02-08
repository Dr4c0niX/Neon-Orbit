'use client';

import { useState, useEffect } from 'react';
import UserCard from '@/components/UserCard';
import CreateServerCard from '@/components/CreateServerCard';
import JoinServerCard from '@/components/JoinServerCard';
import SolarSystem from '@/components/serverlist/solarsystem/SolarSystem';
import ServerList from '@/components/serverlist/list/ServerList';
import { serversApi } from '@/services/api';

const MAX_SERVERS_FOR_SOLAR = 24; // 24 serveurs max pour afficher SolarSystem

export default function HomePage() {
  const [servers, setServers] = useState([]);
  const [loading, setLoading] = useState(true);
  const useSolarSystem = servers.length <= MAX_SERVERS_FOR_SOLAR; // <24 solarsystem , >24 liste

  const fetchServers = async () => {
    try {
      const data = await serversApi.list();
      setServers(data || []);
    } catch (error) {
      console.error("Failed to fetch servers", error);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchServers();
  }, []);

  // affichage mobile <768px (md tailwind)
  const MobileView = (
    <div className="w-full h-full flex flex-col p-4 gap-4 overflow-auto md:hidden">
      <div className="w-full">
        <UserCard />
      </div>

      <div className="w-full flex-1 min-h-[300px]">
        {loading ? (
          <div className="flex flex-col items-center gap-4 py-8">
             <div className="w-12 h-12 border-4 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin"></div>
             <p className="text-cyan-500/50 text-xs tracking-widest uppercase">Scan du secteur...</p>
          </div>
        ) : servers.length === 0 ? (
          <div className="flex flex-col items-center justify-center text-center p-6">
            <div className="w-24 h-24 mb-4 rounded-full bg-white/5 border border-white/10 flex items-center justify-center animate-pulse">
                <div className="w-16 h-16 rounded-full bg-black border border-white/5"></div>
            </div>
            <h2 className="text-xl font-bold text-white/40 tracking-[0.2em] mb-2 uppercase" style={{ fontFamily: "'Square Game', sans-serif" }}>
                Vide Sideral
            </h2>
            <p className="text-sm text-cyan-400/60 max-w-xs">
                Aucune planète détectée dans ce système.<br/>
                Utilisez les contrôles ci-dessous pour en créer ou rejoindre une.
            </p>
          </div>
        ) : (
          <ServerList servers={servers} />
        )}
      </div>

      <div className="w-full flex flex-col gap-3">
        <JoinServerCard />
        <CreateServerCard onCreated={fetchServers} />
      </div>
    </div>
  );

  // affichage desktop >767px (md tailwind)
  const DesktopView = (
    <div className="hidden md:flex w-full h-full p-6 gap-6 relative overflow-hidden bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl">
      <div className="flex-1 relative flex items-center justify-center border border-white/10 rounded-2xl bg-[#030305] overflow-hidden shadow-inner shadow-black">
        {loading ? (
          <div className="flex flex-col items-center gap-4">
             <div className="w-16 h-16 border-4 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin"></div>
             <p className="text-cyan-500/50 text-xs tracking-widest uppercase">Scan du secteur...</p>
          </div>
        ) : servers.length === 0 ? (
          <div className="flex flex-col items-center justify-center text-center p-8 relative z-10">
            <div className="w-32 h-32 mb-6 rounded-full bg-white/5 border border-white/10 flex items-center justify-center animate-pulse">
                <div className="w-24 h-24 rounded-full bg-black border border-white/5"></div>
            </div>
            <h2 className="text-2xl font-bold text-white/40 tracking-[0.3em] mb-2 uppercase" style={{ fontFamily: "'Square Game', sans-serif" }}>
                Vide Sideral
            </h2>
            <p className="text-sm text-cyan-400/60 max-w-md">
                Aucune planète détectée dans ce système.<br/>
                Utilisez le panneau de commande à droite pour initialiser une nouvelle planète ou en rejoindre une existante.
            </p>
          </div>
        ) : (
          <>
            {/* solarsystem que si > 1024px (lg tailwind) */}
            {useSolarSystem ? (
              <div className="hidden lg:block w-full h-full">
                <SolarSystem servers={servers} />
              </div>
            ) : null}

            {/* serverlist si pas de solarsystem */}
            <div className={useSolarSystem ? 'block lg:hidden w-full h-full' : 'block w-full h-full'}>
              <ServerList servers={servers} />
            </div>
          </>
        )}
      </div>

      <div className="w-1/4 min-w-[320px] flex flex-col gap-4 h-full relative z-20">
        <UserCard />
        <div className="flex-1 flex flex-col gap-4 overflow-y-auto pr-1">
            <JoinServerCard />
            <CreateServerCard onCreated={fetchServers} />
        </div>
      </div>
    </div>
  );

  return (
    <>
      {MobileView}
      {DesktopView}
    </>
  );
}