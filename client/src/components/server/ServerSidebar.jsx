'use client';

import { useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import Image from 'next/image';
import Link from 'next/link';
import { getImageUrl } from '@/services/imageUtils';
import { channelsApi } from '@/services/api';

export default function ServerSidebar({ server, channels = [], activeChannelId, onChannelSelect, userRole, onChannelCreated, onOpenSettings }) {
  const [isCreating, setIsCreating] = useState(false);
  const [newChannelName, setNewChannelName] = useState('');
  const [editingId, setEditingId] = useState(null);
  const [editName, setEditName] = useState('');
  const [isLoading, setIsLoading] = useState(false);

  const canManageChannels = userRole >= 1;

  if (!server) return null;

  const handleCreateSubmit = async (e) => {
    e.preventDefault();
    if (!newChannelName.trim()) return;
    setIsLoading(true);
    try {
        await channelsApi.create(server.id, newChannelName);
        setNewChannelName('');
        setIsCreating(false);
        if (onChannelCreated) onChannelCreated();
    } catch (error) {
        console.error("Failed to create channel", error);
    } finally {
        setIsLoading(false);
    }
  };

  const startEditing = (e, channel) => {
    e.stopPropagation();
    setEditingId(channel.id);
    setEditName(channel.name);
  };

  const handleUpdateChannel = async (e) => {
    e.preventDefault();
    if (!editName.trim()) return;
    try {
        await channelsApi.update(editingId, editName);
        setEditingId(null);
        setEditName('');
        if (onChannelCreated) onChannelCreated();
    } catch (error) {
        console.error("Failed to update channel", error);
    }
  };

  const handleDeleteChannel = async (e, channelId) => {
    e.stopPropagation();
    if (!confirm("Voulez-vous vraiment supprimer ce canal ?")) return;
    try {
        await channelsApi.delete(channelId);
        if (onChannelCreated) onChannelCreated();
    } catch (error) {
        console.error("Failed to delete channel", error);
    }
  };


  return (
    <motion.aside 
      className="w-64 flex flex-col h-full bg-black/40 backdrop-blur-xl border-r border-white/10 shrink-0 relative"
      initial={{ x: -50, opacity: 0 }}
      animate={{ x: 0, opacity: 1 }}
      transition={{ duration: 0.5 }}
    >
      <div className="p-4 border-b border-white/10 bg-white/[0.02]">
        <Link href="/home" className="flex items-center gap-2 text-xs text-white/40 hover:text-cyan-400 transition-colors mb-4 group">
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-3 h-3 group-hover:-translate-x-1 transition-transform">
            <path strokeLinecap="round" strokeLinejoin="round" d="M10.5 19.5L3 12m0 0l7.5-7.5M3 12h18" />
          </svg>
          RETOUR ORBITE
        </Link>
        
        <div className="flex items-center justify-between group">
            <div className="flex items-center gap-3 overflow-hidden flex-1 min-w-0">
                <div className="w-10 h-10 rounded-lg overflow-hidden border border-white/20 shrink-0">
                    <Image 
                        src={getImageUrl(server.icon_url || '/chat-assets/server_avatar/sdefault.png')}
                        alt={server.name}
                        width={40}
                        height={40}
                        className="w-full h-full object-cover"
                        unoptimized
                    />
                </div>
                <h1 className="font-bold text-white truncate text-sm tracking-wide">
                    {server.name}
                </h1>
            </div>

            <button 
                onClick={onOpenSettings}
                className="p-2 hover:bg-white/10 rounded-lg text-white/40 hover:text-cyan-400 transition-all shrink-0"
                title="Paramètres du serveur"
            >
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                    <path strokeLinecap="round" strokeLinejoin="round" d="M9.594 3.94c.09-.542.56-.94 1.11-.94h2.593c.55 0 1.02.398 1.11.94l.213 1.281c.063.374.313.686.645.87.074.04.147.083.22.127.324.196.72.257 1.075.124l1.217-.456a1.125 1.125 0 011.37.49l1.296 2.247a1.125 1.125 0 01-.26 1.431l-1.003.827c-.293.24-.438.613-.431.992a6.759 6.759 0 010 .255c-.007.378.138.75.43.99l1.005.828c.424.35.534.954.26 1.43l-1.298 2.247a1.125 1.125 0 01-1.369.491l-1.217-.456c-.355-.133-.75-.072-1.076.124a6.57 6.57 0 01-.22.128c-.331.183-.581.495-.644.869l-.213 1.28c-.09.543-.56.941-1.11.941h-2.594c-.55 0-1.02-.398-1.11-.94l-.213-1.281c-.062-.374-.312-.686-.644-.87a6.52 6.52 0 01-.22-.127c-.325-.196-.72-.257-1.076-.124l-1.217.456a1.125 1.125 0 01-1.369-.49l-1.297-2.247a1.125 1.125 0 01.26-1.431l1.004-.827c.292-.24.437-.613.43-.992a6.932 6.932 0 010-.255c.007-.378-.138-.75-.43-.99l-1.004-.828a1.125 1.125 0 01-.26-1.43l1.297-2.247a1.125 1.125 0 011.37-.491l1.216.456c.356.133.751.072 1.076-.124.072-.044.146-.087.22-.128.332-.183.582-.495.644-.869l.214-1.281z" />
                    <path strokeLinecap="round" strokeLinejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                </svg>
            </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-3 space-y-1">
        <div className="px-2 py-2 flex items-center justify-between group">
            <h2 className="text-[10px] font-bold text-white/30 uppercase tracking-widest cursor-default group-hover:text-white/60 transition-colors">
                Salons
            </h2>
            {canManageChannels && (
                <button 
                    onClick={() => setIsCreating(true)}
                    className="text-white/30 hover:text-cyan-400 transition-colors p-1"
                    title="Créer un channel"
                >
                    <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-3 h-3">
                        <path strokeLinecap="round" strokeLinejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
                    </svg>
                </button>
            )}
        </div>

        <AnimatePresence>
            {isCreating && (
                <motion.form 
                    initial={{ opacity: 0, y: -10, height: 0 }}
                    animate={{ opacity: 1, y: 0, height: 'auto' }}
                    exit={{ opacity: 0, y: -10, height: 0 }}
                    onSubmit={handleCreateSubmit}
                    className="px-1 mb-2 overflow-hidden"
                >
                    <div className="bg-white/5 border border-white/10 rounded-lg p-2 flex flex-col gap-2">
                        <input 
                            autoFocus
                            type="text" 
                            placeholder="nom-du-salon" 
                            className="w-full bg-transparent text-sm text-white placeholder-white/20 focus:outline-none border-b border-white/10 pb-1"
                            value={newChannelName}
                            onChange={(e) => setNewChannelName(e.target.value.toLowerCase().replace(/\s+/g, '-'))}
                        />
                        <div className="flex justify-end gap-2 text-[10px]">
                            <button type="button" onClick={() => setIsCreating(false)} className="px-2 py-1 hover:text-white/80 text-white/40">Annuler</button>
                            <button type="submit" disabled={isLoading || !newChannelName} className="px-2 py-1 bg-cyan-500/20 text-cyan-400 rounded hover:bg-cyan-500/30">Créer</button>
                        </div>
                    </div>
                </motion.form>
            )}
        </AnimatePresence>

        {channels.length === 0 && !isCreating ? (
           <div className="px-2 py-4 text-xs text-white/40 italic">Aucun salon trouvé</div>
        ) : (
          channels.map((channel) => (
             <div key={channel.id} className="relative group/channel">
                
                {editingId === channel.id ? (
                    <form onSubmit={handleUpdateChannel} className="px-1 py-1">
                        <div className="bg-white/5 border border-cyan-500/30 rounded-lg p-1 flex items-center">
                            <input 
                                autoFocus
                                type="text" 
                                className="w-full bg-transparent text-sm text-white px-2 focus:outline-none"
                                value={editName}
                                onChange={(e) => setEditName(e.target.value.toLowerCase().replace(/\s+/g, '-'))}
                                onKeyDown={(e) => {
                                    if (e.key === 'Escape') {
                                        setEditingId(null);
                                        setEditName('');
                                    }
                                }}
                            />
                            <button type="submit" className="text-cyan-400 hover:text-cyan-300 px-1">✓</button>
                        </div>
                    </form>
                ) : (
                    <button
                        onClick={() => onChannelSelect(channel)}
                        className={`w-full flex items-center gap-2 px-3 py-2 rounded-lg transition-all duration-200 ${
                            activeChannelId === channel.id 
                            ? 'bg-cyan-500/10 text-cyan-400 shadow-[0_0_15px_rgba(0,255,255,0.1)]' 
                            : 'text-white/50 hover:bg-white/5 hover:text-white'
                        }`}
                    >
                        <span className={`text-lg ${activeChannelId === channel.id ? 'opacity-100' : 'opacity-40'}`}>#</span>
                        <span className="text-sm font-medium truncate flex-1 text-left">{channel.name}</span>
                        
                        {canManageChannels && (
                            <div className="flex items-center gap-1 opacity-0 group-hover/channel:opacity-100 transition-opacity">
                                <span 
                                    onClick={(e) => startEditing(e, channel)}
                                    className="p-1 hover:bg-white/10 rounded cursor-pointer text-white/40 hover:text-white"
                                    title="Modifier"
                                >
                                    <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-3 h-3">
                                        <path strokeLinecap="round" strokeLinejoin="round" d="M16.862 4.487l1.687-1.688a1.875 1.875 0 112.652 2.652L10.582 16.07a4.5 4.5 0 01-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 011.13-1.897l8.932-8.931zm0 0L19.5 7.125M18 14v4.75A2.25 2.25 0 0115.75 21H5.25A2.25 2.25 0 013 18.75V8.25A2.25 2.25 0 015.25 6H10" />
                                    </svg>
                                </span>
                                <span 
                                    onClick={(e) => handleDeleteChannel(e, channel.id)}
                                    className="p-1 hover:bg-red-500/20 rounded cursor-pointer text-white/40 hover:text-red-400"
                                    title="Supprimer"
                                >
                                    <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-3 h-3">
                                        <path strokeLinecap="round" strokeLinejoin="round" d="M14.74 9l-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 01-2.244 2.077H8.084a2.25 2.25 0 01-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 00-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 013.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 00-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 00-7.5 0" />
                                    </svg>
                                </span>
                            </div>
                        )}

                        {activeChannelId === channel.id && !canManageChannels && (
                            <motion.div 
                                layoutId="activeChannel"
                                className="ml-auto w-1.5 h-1.5 rounded-full bg-cyan-400 shadow-[0_0_8px_rgb(34,211,238)]" 
                            />
                        )}
                    </button>
                )}
             </div>
          ))
        )}
      </div>

      <div className="p-3 border-t border-white/10 text-[10px] text-center text-white/20 tracking-widest uppercase">
         Signal Stable
      </div>
    </motion.aside>
  );
}