import { useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import Image from 'next/image';
import { membersApi } from '@/services/api';
import { getImageUrl } from '@/services/imageUtils';

const ROLES = {
    0: { label: 'Astronaute', color: 'text-white/60', bg: 'bg-white/10' },
    1: { label: 'Copilote', color: 'text-yellow-400', bg: 'bg-yellow-500/20' },
    2: { label: 'Commandant', color: 'text-cyan-400', bg: 'bg-cyan-500/20' }
};

export default function MemberManagement({ 
    members = [], 
    serverId, 
    currentUserId, 
    userRole, 
    onMembersUpdate 
}) {
    const [isLoading, setIsLoading] = useState(false);
    const [editingMemberId, setEditingMemberId] = useState(null);
    const [confirmTransfer, setConfirmTransfer] = useState(null);
    const [searchQuery, setSearchQuery] = useState('');

    const isOwner = userRole === 2;

    const filteredMembers = members.filter(m => 
        m.username?.toLowerCase().includes(searchQuery.toLowerCase())
    );

    const handleRoleChange = async (targetUserId, newRole) => {
        if (newRole === 2) {
            setConfirmTransfer(targetUserId);
            return;
        }

        setIsLoading(true);
        try {
            await membersApi.updateRole(serverId, targetUserId, newRole);
            onMembersUpdate?.();
            setEditingMemberId(null);
        } catch (error) {
            console.error('Erreur changement de rôle:', error);
            alert(error.response?.data?.error || 'Erreur lors du changement de rôle');
        } finally {
            setIsLoading(false);
        }
    };

    const handleTransferOwnership = async (newOwnerId) => {
        setIsLoading(true);
        try {
            await membersApi.transferOwnership(serverId, newOwnerId);
            onMembersUpdate?.();
            setConfirmTransfer(null);
            setEditingMemberId(null);
        } catch (error) {
            console.error('Erreur transfert propriété:', error);
            alert(error.response?.data?.error || 'Erreur lors du transfert');
        } finally {
            setIsLoading(false);
        }
    };

    const handleKickMember = async (targetUserId) => {
        if (!confirm('Êtes-vous sûr de vouloir exclure ce membre?')) return;

        setIsLoading(true);
        try {
            await membersApi.kick(serverId, targetUserId);
            onMembersUpdate?.();
        } catch (error) {
            console.error('Erreur exclusion:', error);
            alert(error.response?.data?.error || "Erreur lors de l'exclusion");
        } finally {
            setIsLoading(false);
        }
    };

    const canManageMember = (targetMember) => {
        if (targetMember.user_id === currentUserId) return false;
        return isOwner;
    };

    return (
        <div className="space-y-4 relative">
            <div className="relative">
                <input
                    type="text"
                    placeholder="Rechercher un membre..."
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    className="w-full bg-white/5 border border-white/10 rounded-lg px-4 py-2 pl-10 text-sm text-white placeholder-white/30 focus:outline-none focus:border-cyan-500/50"
                />
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4 absolute left-3 top-1/2 -translate-y-1/2 text-white/30">
                    <path strokeLinecap="round" strokeLinejoin="round" d="M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607z" />
                </svg>
            </div>

            <div className="flex gap-4 text-xs text-white/40">
                <span>👑 {members.filter(m => m.role === 2).length} Propriétaire</span>
                <span>⭐ {members.filter(m => m.role === 1).length} Admins</span>
                <span>👤 {members.filter(m => m.role === 0).length} Membres</span>
            </div>

            <div className="space-y-1 max-h-[400px] overflow-y-auto pr-2">
                {filteredMembers.map((member) => (
                    <div 
                        key={member.user_id}
                        className="flex items-center gap-3 p-3 rounded-lg bg-white/[0.02] hover:bg-white/5 transition-colors group"
                    >
                        <div className="w-10 h-10 rounded-full overflow-hidden border border-white/10 shrink-0">
                            <Image
                                src={getImageUrl(member.avatar_url || '/chat-assets/user_avatar/default.png')}
                                alt={member.username || 'User'}
                                width={40}
                                height={40}
                                className="w-full h-full object-cover"
                                unoptimized
                            />
                        </div>

                        <div className="flex-1 min-w-0">
                            <div className="flex items-center gap-2">
                                <span className="text-white font-medium truncate">
                                    {member.username || 'Utilisateur'}
                                </span>
                                {member.user_id === currentUserId && (
                                    <span className="text-[10px] px-1.5 py-0.5 bg-cyan-500/10 text-cyan-400 rounded">vous</span>
                                )}
                            </div>
                            
                            {editingMemberId === member.user_id ? (
                                <div className="flex gap-1 mt-1.5 flex-wrap">
                                    {[0, 1, 2].map((role) => (
                                        <button
                                            key={role}
                                            onClick={() => handleRoleChange(member.user_id, role)}
                                            disabled={isLoading || role === member.role}
                                            className={`text-[10px] px-2 py-1 rounded transition-all ${
                                                role === member.role 
                                                    ? `${ROLES[role].bg} ${ROLES[role].color} ring-1 ring-current` 
                                                    : 'bg-white/5 text-white/40 hover:bg-white/10 hover:text-white'
                                            } disabled:opacity-50`}
                                        >
                                            {ROLES[role].label}
                                        </button>
                                    ))}
                                    <button
                                        onClick={() => setEditingMemberId(null)}
                                        className="text-[10px] px-2 py-1 text-white/40 hover:text-white"
                                    >
                                        ✕
                                    </button>
                                </div>
                            ) : (
                                <span className={`inline-block mt-1 text-[10px] px-2 py-0.5 rounded ${ROLES[member.role]?.bg} ${ROLES[member.role]?.color}`}>
                                    {ROLES[member.role]?.label}
                                </span>
                            )}
                        </div>

                        {canManageMember(member) && editingMemberId !== member.user_id && (
                            <div className="flex gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                                <button
                                    onClick={() => setEditingMemberId(member.user_id)}
                                    className="p-2 hover:bg-white/10 rounded-lg text-white/40 hover:text-cyan-400 transition-colors"
                                    title="Modifier le rôle"
                                >
                                    <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
                                        <path strokeLinecap="round" strokeLinejoin="round" d="M16.862 4.487l1.687-1.688a1.875 1.875 0 112.652 2.652L10.582 16.07a4.5 4.5 0 01-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 011.13-1.897l8.932-8.931zm0 0L19.5 7.125" />
                                    </svg>
                                </button>
                                {member.role < 2 && (
                                    <button
                                        onClick={() => handleKickMember(member.user_id)}
                                        className="p-2 hover:bg-red-500/10 rounded-lg text-white/40 hover:text-red-400 transition-colors"
                                        title="Exclure"
                                    >
                                        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
                                            <path strokeLinecap="round" strokeLinejoin="round" d="M22 10.5h-6m-2.25-4.125a3.375 3.375 0 11-6.75 0 3.375 3.375 0 016.75 0zM4 19.235v-.11a6.375 6.375 0 0112.75 0v.109A12.318 12.318 0 0110.374 21c-2.331 0-4.512-.645-6.374-1.766z" />
                                        </svg>
                                    </button>
                                )}
                            </div>
                        )}
                    </div>
                ))}

                {filteredMembers.length === 0 && (
                    <div className="text-center py-8 text-white/30 text-sm">
                        Aucun membre trouvé
                    </div>
                )}
            </div>

            <AnimatePresence>
                {confirmTransfer && (
                    <motion.div
                        initial={{ opacity: 0 }}
                        animate={{ opacity: 1 }}
                        exit={{ opacity: 0 }}
                        className="absolute inset-0 bg-black/90 backdrop-blur-sm flex items-center justify-center rounded-lg"
                    >
                        <motion.div
                            initial={{ scale: 0.9 }}
                            animate={{ scale: 1 }}
                            exit={{ scale: 0.9 }}
                            className="bg-red-500/10 border border-red-500/30 rounded-xl p-2 max-w-sm text-center"
                        >
                            <h3 className="text-red-400 font-bold text-lg mb-2">Transfert de propriété</h3>
                            <p className="text-white/60 text-sm mb-4">
                                Vous êtes sur le point de transférer la propriété du serveur.
                                <br /><br />
                                <strong className="text-white/80">Vous deviendrez Admin</strong> et perdrez vos droits de propriétaire.
                            </p>
                            <div className="flex gap-3 justify-center">
                                <button
                                    onClick={() => setConfirmTransfer(null)}
                                    className="px-4 py-2 bg-white/10 text-white rounded-lg hover:bg-white/20 transition-colors"
                                >
                                    Annuler
                                </button>
                                <button
                                    onClick={() => handleTransferOwnership(confirmTransfer)}
                                    disabled={isLoading}
                                    className="px-4 py-2 bg-red-500/20 text-red-400 rounded-lg hover:bg-red-500/30 transition-colors disabled:opacity-50"
                                >
                                    {isLoading ? 'Transfert...' : 'Confirmer le transfert'}
                                </button>
                            </div>
                        </motion.div>
                    </motion.div>
                )}
            </AnimatePresence>
        </div>
    );
}