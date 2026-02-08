import { useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import ServerEditForm from './ServerEditForm';
import MemberManagement from './MemberManagement';
import InviteManagement from './InviteManagement';
import LeaveServerManagement from './LeaveServerManagement';

export default function ServerSettings({ 
    server, 
    userRole, 
    serverId,
    members,
    currentUserId,
    onServerUpdate,
    onMembersUpdate,
    onClose 
}) {
    const [activeTab, setActiveTab] = useState('general');
    
    const isOwner = userRole === 2;
    const isAdmin = userRole >= 1;

    const tabs = [
        { id: 'general', label: 'Général', show: true },
        { id: 'invites', label: 'Invitations', show: isAdmin },
        { id: 'members', label: 'Membres', show: isOwner },
        { id: 'danger', label: 'Zone Danger', show: true },
    ].filter(tab => tab.show);

    return (
        <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            className="fixed inset-0 bg-black/80 backdrop-blur-sm z-50 flex items-center justify-center p-4"
            onClick={onClose}
        >
            <motion.div
                initial={{ scale: 0.9, opacity: 0, y: 20 }}
                animate={{ scale: 1, opacity: 1, y: 0 }}
                exit={{ scale: 0.9, opacity: 0, y: 20 }}
                transition={{ type: "spring", damping: 25, stiffness: 300 }}
                className="bg-[#0a0a0f] border border-white/10 rounded-xl w-full max-w-2xl max-h-[85vh] overflow-hidden flex"
                onClick={(e) => e.stopPropagation()}
            >
                <div className="w-48 bg-black/40 border-r border-white/10 p-3 flex flex-col">
                    <h2 className="text-xs font-bold text-white/30 uppercase tracking-widest px-3 py-2 mb-2">
                        Paramètres
                    </h2>
                    
                    <nav className="flex-1 space-y-1">
                        {tabs.map((tab) => (
                            <button
                                key={tab.id}
                                onClick={() => setActiveTab(tab.id)}
                                className={`w-full flex items-center gap-2 px-3 py-2 rounded-lg text-sm transition-all ${
                                    activeTab === tab.id
                                        ? 'bg-cyan-500/10 text-cyan-400'
                                        : 'text-white/50 hover:bg-white/5 hover:text-white'
                                }`}
                            >
                                <span>{tab.icon}</span>
                                <span>{tab.label}</span>
                            </button>
                        ))}
                    </nav>

                    <div className="mt-auto pt-3 border-t border-white/10">
                        <div className="px-3 py-2 text-[10px] text-white/20 uppercase tracking-wider">
                            {server?.name}
                        </div>
                    </div>
                </div>

                <div className="flex-1 flex flex-col overflow-hidden">
                    <div className="p-4 border-b border-white/10 flex items-center justify-between">
                        <h2 className="text-lg font-bold text-white">
                            {tabs.find(t => t.id === activeTab)?.label}
                        </h2>
                        <button 
                            onClick={onClose}
                            className="p-2 text-white/40 hover:text-white hover:bg-white/10 rounded-lg transition-colors"
                        >
                            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-5 h-5">
                                <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
                            </svg>
                        </button>
                    </div>

                    <div className="flex-1 overflow-y-auto p-4">
                        <AnimatePresence mode="wait">
                            {activeTab === 'general' && (
                                <motion.div
                                    key="general"
                                    initial={{ opacity: 0, x: 10 }}
                                    animate={{ opacity: 1, x: 0 }}
                                    exit={{ opacity: 0, x: -10 }}
                                >
                                    <ServerEditForm 
                                        server={server}
                                        isOwner={isOwner}
                                        onUpdate={onServerUpdate}
                                    />
                                </motion.div>
                            )}

                            {activeTab === 'invites' && isAdmin && (
                                <motion.div
                                    key="invites"
                                    initial={{ opacity: 0, x: 10 }}
                                    animate={{ opacity: 1, x: 0 }}
                                    exit={{ opacity: 0, x: -10 }}
                                >
                                    <InviteManagement 
                                        serverId={serverId}
                                        userRole={userRole}
                                    />
                                </motion.div>
                            )}

                            {activeTab === 'members' && isOwner && (
                                <motion.div
                                    key="members"
                                    initial={{ opacity: 0, x: 10 }}
                                    animate={{ opacity: 1, x: 0 }}
                                    exit={{ opacity: 0, x: -10 }}
                                >
                                    <MemberManagement 
                                        members={members}
                                        serverId={serverId}
                                        currentUserId={currentUserId}
                                        userRole={userRole}
                                        onMembersUpdate={onMembersUpdate}
                                    />
                                </motion.div>
                            )}

                            {activeTab === 'danger' && (
                                <motion.div
                                    key="danger"
                                    initial={{ opacity: 0, x: 10 }}
                                    animate={{ opacity: 1, x: 0 }}
                                    exit={{ opacity: 0, x: -10 }}
                                >
                                    <LeaveServerManagement 
                                        serverId={serverId}
                                        serverName={server?.name}
                                        isOwner={isOwner}
                                        onClose={onClose}
                                    />
                                </motion.div>
                            )}
                        </AnimatePresence>
                    </div>
                </div>
            </motion.div>
        </motion.div>
    );
}