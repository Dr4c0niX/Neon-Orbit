'use client';

import { motion } from 'motion/react';
import Link from 'next/link';

export default function SunCore({ activeServer }) {
  if (!activeServer) return null;

  return (
    <div className="relative group w-32 h-32 flex items-center justify-center">
      <div className="absolute inset-0 bg-gradient-to-tr from-cyan-500/30 to-fuchsia-500/30 rounded-full blur-xl animate-pulse"></div>
      <div className="absolute inset-2 bg-gradient-to-bl from-cyan-400/20 to-fuchsia-400/20 rounded-full blur-lg"></div>

      <Link href={`/server/${activeServer.id}`} className="relative z-10 w-full h-full">
        <motion.button
          className="w-full h-full rounded-full border border-white/20 bg-black/40 backdrop-blur-sm flex flex-col items-center justify-center transition-all hover:border-cyan-400/50 hover:bg-black/60"
          whileHover={{ scale: 1.05 }}
          whileTap={{ scale: 0.95 }}
        >
          <span className="text-[10px] uppercase tracking-widest text-white/50 mb-1">Entrer sur</span>
          <span className="text-sm font-bold text-transparent bg-clip-text bg-gradient-to-r from-cyan-400 to-fuchsia-400 max-w-[90%] truncate px-2">
            {activeServer.name}
          </span>
          <div className="mt-2 text-cyan-400 animate-bounce">
             <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 14l-7 7m0 0l-7-7m7 7V3" /></svg>
          </div>
        </motion.button>
      </Link>
    </div>
  );
}