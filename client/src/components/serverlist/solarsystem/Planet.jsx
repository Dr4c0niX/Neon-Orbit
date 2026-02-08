'use client';

import { motion, AnimatePresence } from 'motion/react';
import Image from 'next/image';
import { getImageUrl } from '@/services/imageUtils';

export default function Planet({ server, radius, orbitDuration, isActive, onSelect, diameter }) {
  const angleInRadians = (server.angle * Math.PI) / 180;
  const x = Math.cos(angleInRadians) * radius;
  const y = Math.sin(angleInRadians) * radius;

  return (
    <motion.div
      className="absolute cursor-pointer pointer-events-auto"
      style={{
        left: `calc(50% + ${x}px - ${diameter/2}px)`,
        top: `calc(50% + ${y}px - ${diameter/2}px)`,
        width: diameter,
        height: diameter,
      }}
      animate={{
        scale: isActive ? 1.2 : 1,
        rotate: -360,
      }}
      transition={{ 
        scale: { duration: 0.3 },
        rotate: { 
          duration: orbitDuration, 
          repeat: Infinity, 
          ease: "linear" 
        }
      }}
      onClick={(e) => {
        e.stopPropagation();
        onSelect();
      }}
    >
      <div className="relative group w-full h-full">
        <AnimatePresence>
          {isActive && (
            <motion.div
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: -diameter/2 - 5 }}
              exit={{ opacity: 0 }}
              className="absolute left-1/2 -translate-x-1/2 whitespace-nowrap px-3 py-1 bg-black/80 border border-cyan-500/30 rounded-full text-[10px] font-bold text-cyan-300 pointer-events-none z-50 shadow-[0_0_15px_rgba(0,255,255,0.2)]"
            >
              {server.name}
            </motion.div>
          )}
        </AnimatePresence>

        <div className={`absolute -inset-2 rounded-full transition-opacity duration-500 ${isActive ? 'bg-cyan-500/20 blur-md opacity-100' : 'opacity-0 group-hover:opacity-50'}`}></div>

        <div className={`relative w-full h-full rounded-full overflow-hidden border-2 transition-all duration-300 bg-black ${
            isActive 
            ? 'border-cyan-400 shadow-[0_0_20px_rgba(34,211,238,0.4)]' 
            : 'border-white/20 group-hover:border-cyan-500/50'
        }`}>
            
            <Image
                src={getImageUrl(server.icon_url || '/chat-assets/server_avatar/sdefault.png')}
                alt={server.name}
                width={80}
                height={80}
                className={`w-full h-full object-cover transition-all duration-500 ${!isActive && 'grayscale group-hover:grayscale-0 contrast-125'}`}
                unoptimized={true}
            />

            <div 
                className="absolute inset-0 rounded-full pointer-events-none"
                style={{
                    background: 'radial-gradient(circle at 30% 30%, rgba(255,255,255,0.1) 0%, rgba(0,0,0,0.1) 50%, rgba(0,0,0,0.8) 100%)',
                    boxShadow: 'inset -2px -2px 10px rgba(0,0,0,0.8)'
                }}
            ></div>
        </div>
      </div>
    </motion.div>
  );
}