'use client';

import { motion } from 'motion/react';
import Planet from './Planet';

export default function OrbitRing({ orbit, orbitDuration, activeServerId, onSelect }) {
  return (
    <motion.div
      className="absolute rounded-full border border-white/5 pointer-events-none"
      style={{
        width: orbit.radius * 2,
        height: orbit.radius * 2,
      }}
      animate={{ rotate: 360 }}
      transition={{ 
        duration: orbitDuration, 
        repeat: Infinity, 
        ease: "linear" 
      }}
    >
      {orbit.servers.map((server) => (
        <Planet 
          key={server.id} 
          server={server} 
          radius={orbit.radius}
          orbitDuration={orbitDuration}
          isActive={server.id === activeServerId}
          onSelect={() => onSelect(server.id)}
          diameter={server.id === activeServerId ? 60 : 48}
        />
      ))}
    </motion.div>
  );
}