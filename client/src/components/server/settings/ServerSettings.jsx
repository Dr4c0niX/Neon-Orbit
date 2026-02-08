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
        { id: 'general', label: 'Général', icon: (
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M10.343 3.94c.09-.542.56-.94 1.11-.94h1.093c.55 0 1.02.398 1.11.94l.149.894c.07.424.384.764.78.93.398.164.855.142 1.205-.108l.737-.527a1.125 1.125 0 011.45.12l.773.774a1.125 1.125 0 01.12 1.45l-.527.737c-.25.35-.272.806-.107 1.204.165.397.505.71.93.78l.894.15c.542.09.94.56.94 1.109v1.094c0 .55-.398 1.02-.94 1.11l-.894.149c-.424.07-.764.383-.929.78-.165.398-.143.854.107 1.204l.527.738a1.125 1.125 0 01-.12 1.45l-.774.773a1.125 1.125 0 01-1.449.12l-.738-.527c-.35-.25-.806-.272-1.203-.107-.397.165-.71.505-.781.929l-.149.894c-.09.542-.56.94-1.11.94h-1.094c-.55 0-1.019-.398-1.11-.94l-.148-.894c-.071-.424-.384-.764-.781-.93-.398-.164-.854-.142-1.204.108l-.738.527a1.125 1.125 0 01-1.45-.12l-.773-.774a1.125 1.125 0 01-.12-1.45l.527-.737c.25-.35.273-.806.108-1.204-.165-.397-.505-.71-.93-.78l-.894-.15c-.542-.09-.94-.56-.94-1.109v-1.094c0-.55.398-1.02.94-1.11l.894-.149c.424-.07.765-.383.93-.78.165-.398.143-.854-.107-1.204l-.527-.738a1.125 1.125 0 01.12-1.45l.774-.773a1.125 1.125 0 011.45-.12l.737.527c.35.25.807.272 1.204.107.397-.165.71-.505.78-.929l.15-.894z" />
                <path strokeLinecap="round" strokeLinejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
            </svg>
        ), show: true },
        { id: 'invites', label: 'Invitations', icon: (
             <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M15.666 3.888A2.25 2.25 0 0013.5 2.25h-3c-1.03 0-1.9.693-2.166 1.638m7.332 0c.055.194.084.4.084.612v0a.75.75 0 01-.75.75H9a.75.75 0 01-.75-.75v0c0-.212.03-.418.084-.612m7.332 0c.646.049 1.288.11 1.927.184 1.1.128 1.907 1.077 1.907 2.185V19.5a2.25 2.25 0 01-2.25 2.25H6.75A2.25 2.25 0 014.5 19.5V6.257c0-1.108.806-2.057 1.907-2.185a48.208 48.208 0 011.927-.184" />
            </svg>
        ), show: isAdmin },
        { id: 'members', label: 'Membres', icon: (
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M15.75 6a3.75 3.75 0 11-7.5 0 3.75 3.75 0 017.5 0zM4.501 20.118a7.5 7.5 0 0114.998 0A17.933 17.933 0 0112 21.75c-2.676 0-5.216-.584-7.499-1.632z" />
            </svg>
        ), show: isOwner },
        { id: 'danger', label: 'Danger', icon: (
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126zM12 15.75h.007v.008H12v-.008z" />
            </svg>
        ), show: true },
    ].filter(tab => tab.show);

    return (
        <motion.div
            className="fixed inset-0 bg-black/80 backdrop-blur-sm z-50 flex items-end sm:items-center justify-center p-0 sm:p-4"
            onClick={onClose}
        >
            <motion.div
                className="bg-[#0a0a0f] border-t sm:border border-white/10 rounded-t-2xl sm:rounded-xl w-full max-w-2xl h-[92vh] sm:max-h-[85vh] overflow-hidden flex flex-col sm:flex-row"
                onClick={(e) => e.stopPropagation()}
            >
                {/* barre horizontale sur mobile */}
                <div className="w-full sm:w-48 bg-black/40 border-b sm:border-b-0 sm:border-r border-white/10 p-2 sm:p-3 flex flex-row sm:flex-col overflow-x-auto sm:overflow-visible no-scrollbar shrink-0">
                    <h2 className="hidden sm:block text-xs font-bold text-white/30 uppercase tracking-widest px-3 py-2 mb-2">
                        Paramètres
                    </h2>
                    
                    <nav className="flex flex-row sm:flex-col gap-1 w-full min-w-max sm:min-w-0">
                        {tabs.map((tab) => (
                            <button
                                key={tab.id}
                                onClick={() => setActiveTab(tab.id)}
                                className={`flex items-center gap-2 px-3 py-2 rounded-lg text-sm transition-all whitespace-nowrap ${
                                    activeTab === tab.id
                                        ? 'bg-cyan-500/10 text-cyan-400'
                                        : 'text-white/50 hover:bg-white/5 hover:text-white'
                                }`}
                            >
                                {tab.icon}
                                <span className={activeTab === tab.id ? 'block' : 'hidden sm:block'}>{tab.label}</span>
                            </button>
                        ))}
                    </nav>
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