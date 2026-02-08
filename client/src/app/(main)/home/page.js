'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';
import Image from 'next/image';
import { motion, AnimatePresence } from 'motion/react';
import UserCard from '@/components/UserCard';
import CreateServerCard from '@/components/CreateServerCard';
import JoinServerCard from '@/components/JoinServerCard';
import { serversApi } from '@/services/api';
import { getImageUrl } from '@/services/imageUtils';

export default function HomePage() {
  const [servers, setServers] = useState([]);
  const [loading, setLoading] = useState(true);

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

  return (
    <div className="w-full h-full flex p-6 gap-6 relative overflow-hidden bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl">
      
      <div className="flex-1 relative flex items-center justify-center border border-white/5 rounded-2xl bg-white/[0.02] overflow-hidden">
        {loading ? (
          <div className="w-12 h-12 border-4 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin"></div>
        ) : servers.length === 0 ? (
          <p className="text-white/20 font-light tracking-[0.5em] animate-pulse text-center px-4">
            AUCUNE PLANÈTE DÉTECTÉE<br/>
            <span className="text-xs tracking-normal opacity-50 block mt-2">Créez ou rejoignez un serveur pour commencer</span>
          </p>
        ) : (
          <CircularGallery servers={servers} />
        )}
      </div>

      <div className="w-1/4 min-w-[300px] flex flex-col gap-4 h-full">
        <UserCard />
        <JoinServerCard />
        <CreateServerCard onCreated={fetchServers} />
      </div>

    </div>
  );
}


function CircularGallery({ servers }) {
  const [activeIndex, setActiveIndex] = useState(0);
  const radius = 180;

  const getPosition = (index, total) => {
    if (total === 1) return { x: 0, y: 0 };
    const angle = (index / total) * Math.PI * 2 - Math.PI / 2;
    return {
      x: Math.cos(angle) * radius,
      y: Math.sin(angle) * radius,
    };
  };

  return (
    <div className="relative w-full h-full flex items-center justify-center">
      {servers.length > 1 && (
        <div
            className="absolute border border-white/5 rounded-full"
            style={{ width: radius * 2.2, height: radius * 2.2 }}
        ></div>
      )}

      <div className="relative w-0 h-0"> 
        {servers.map((server, index) => {
          const pos = getPosition(index, servers.length);
          const isActive = index === activeIndex;

          return (
            <motion.div
              key={server.id}
              className="absolute cursor-pointer"
              style={{
                x: pos.x,
                y: pos.y,
              }}
              initial={{ scale: 0, x: 0, y: 0 }}
              animate={{
                scale: isActive ? 1.2 : 1,
                x: pos.x - 40,
                y: pos.y - 40,
                zIndex: isActive ? 50 : 10
              }}
              transition={{ type: "spring", stiffness: 100, damping: 20 }}
              onClick={() => setActiveIndex(index)}
            >
                <AnimatePresence>
                {isActive && (
                    <motion.div
                        initial={{ opacity: 0, y: 10 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: 5 }}
                        className="absolute -top-10 left-1/2 -translate-x-1/2 whitespace-nowrap px-3 py-1 bg-cyan-500/20 border border-cyan-500/50 rounded-full text-xs font-bold text-cyan-300 pointer-events-none"
                    >
                        {server.name}
                    </motion.div>
                )}
                </AnimatePresence>

              <div
                className={`w-20 h-20 rounded-full overflow-hidden border-2 transition-all duration-300 bg-black ${
                  isActive
                    ? 'border-cyan-500 shadow-[0_0_30px_rgba(0,255,255,0.4)]'
                    : 'border-white/20 hover:border-white/50 grayscale hover:grayscale-0'
                }`}
              >
                <Image
                  src={getImageUrl(server.icon_url || '/chat-assets/server_avatar/sdefault.png')}
                  alt={server.name}
                  width={80}
                  height={80}
                  className="w-full h-full object-cover"
                  unoptimized={true}
                />
              </div>
            </motion.div>
          );
        })}

        {servers.length > 0 && (
            <Link href={`/server/${servers[activeIndex].id}`}>
                <motion.button
                className="absolute z-0 w-28 h-28 rounded-full bg-gradient-to-br from-fuchsia-600/20 to-cyan-600/20 border border-white/10 flex items-center justify-center group overflow-hidden"
                style={{ x: "-50%", y: "-50%" }}
                whileHover={{ scale: 1.1 }}
                whileTap={{ scale: 0.95 }}
                >
                <div className="absolute inset-0 bg-cyan-500/10 opacity-0 group-hover:opacity-100 transition-opacity blur-xl"></div>
                <span className="font-bold tracking-widest text-xs opacity-70 group-hover:opacity-100 group-hover:text-cyan-300 transition-all">
                    ENTRER
                </span>
                </motion.button>
            </Link>
        )}
      </div>
    </div>
  );
}