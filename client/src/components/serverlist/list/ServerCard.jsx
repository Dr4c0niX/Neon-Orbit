'use client';

import { motion } from 'motion/react';
import Link from 'next/link';
import Image from 'next/image';
import { getImageUrl } from '@/services/imageUtils';

export default function ServerCard({ server, index }) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ delay: index * 0.05 }}
    >
      <Link href={`/server/${server.id}`}>
        <motion.div
          className="relative group bg-black/40 border border-white/10 rounded-xl overflow-hidden hover:border-cyan-500/50 transition-all duration-300"
          whileHover={{ scale: 1.02 }}
          whileTap={{ scale: 0.98 }}
        >
          {/* Image de fond floue */}
          <div className="absolute inset-0 opacity-20 blur-xl">
            <Image
              src={getImageUrl(server.icon_url || '/chat-assets/server_avatar/sdefault.png')}
              alt=""
              fill
              className="object-cover"
              unoptimized={true}
            />
          </div>

          {/* Contenu */}
          <div className="relative p-6 flex items-center gap-4">
            {/* Icône du serveur */}
            <div className="relative w-16 h-16 flex-shrink-0">
              <div className="absolute inset-0 bg-gradient-to-br from-cyan-500/20 to-fuchsia-500/20 rounded-full blur-md group-hover:blur-lg transition-all"></div>
              <div className="relative w-full h-full rounded-full overflow-hidden border-2 border-white/20 group-hover:border-cyan-400/50 transition-all">
                <Image
                  src={getImageUrl(server.icon_url || '/chat-assets/server_avatar/sdefault.png')}
                  alt={server.name}
                  width={64}
                  height={64}
                  className="w-full h-full object-cover grayscale group-hover:grayscale-0 transition-all duration-300"
                  unoptimized={true}
                />
                {/* Ombrage sphérique */}
                <div 
                  className="absolute inset-0 rounded-full pointer-events-none"
                  style={{
                    background: 'radial-gradient(circle at 30% 30%, rgba(255,255,255,0.1) 0%, rgba(0,0,0,0.1) 50%, rgba(0,0,0,0.8) 100%)',
                    boxShadow: 'inset -2px -2px 6px rgba(0,0,0,0.8)'
                  }}
                ></div>
              </div>
            </div>

            {/* Nom du serveur */}
            <div className="flex-1 min-w-0">
              <h3 className="text-lg font-bold text-white truncate group-hover:text-cyan-400 transition-colors">
                {server.name}
              </h3>
              <p className="text-xs text-white/40 uppercase tracking-wider mt-1">
                Cliquez pour entrer
              </p>
            </div>

            {/* Flèche */}
            <div className="text-cyan-400 opacity-0 group-hover:opacity-100 transition-opacity">
              <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
              </svg>
            </div>
          </div>
        </motion.div>
      </Link>
    </motion.div>
  );
}