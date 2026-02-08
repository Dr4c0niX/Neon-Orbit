import { useState, useEffect } from 'react';
import { useParams } from 'next/navigation';
import { motion } from 'framer-motion';
import { membersApi } from '@/services/api';
import { useAuth } from '@/context/AuthContext';
import { useWebSocket } from '@/context/WebSocketContext';
import UserProfileModal from '@/components/UserProfileModal';
import MemberItem from './MemberItem';

const ROLES = {
    0: { label: 'Astronaute', color: 'text-white/60' },
    1: { label: 'Copilote', color: 'text-yellow-400' },
    2: { label: 'Commandant', color: 'text-cyan-400' }
};

export default function MembersSidebar({ serverId: propServerId, userRole: propUserRole, members: propMembers, onMembersUpdate }) {
    const params = useParams();
    const { user } = useAuth();
    const { isUserOnline } = useWebSocket();
    
    const serverId = propServerId || params?.id;
    
    const [members, setMembers] = useState(propMembers || []);
    const [loading, setLoading] = useState(!propMembers);
    const [userRole, setUserRole] = useState(propUserRole ?? 0);
    const [selectedUser, setSelectedUser] = useState(null);
    const [showProfileModal, setShowProfileModal] = useState(false);

    const fetchMembers = async () => {
        if (!serverId || propMembers) return;
        try {
            const data = await membersApi.list(serverId);
            setMembers(data || []);
            
            if (user) {
                const currentMember = data?.find(m => m.user_id === user.id);
                if (currentMember) {
                    setUserRole(currentMember.role);
                }
            }
        } catch (error) {
            console.error('Erreur chargement membres:', error);
        } finally {
            setLoading(false);
        }
    };

    useEffect(() => {
        if (propMembers) {
            setMembers(propMembers);
            setLoading(false);
        } else {
            fetchMembers();
        }
    }, [serverId, user, propMembers]);

    useEffect(() => {
        if (propUserRole !== undefined) {
            setUserRole(propUserRole);
        }
    }, [propUserRole]);

    const handleUserClick = (member) => {
        setSelectedUser({
            id: member.user_id,
            username: member.username,
            avatar_url: member.avatar_url,
            biography: member.biography,
            link_id: member.link_id,
        });
        setShowProfileModal(true);
    };

    const onlineMembers = members.filter(m => isUserOnline(serverId, m.user_id));
    const offlineMembers = members.filter(m => !isUserOnline(serverId, m.user_id));

    const groupByRole = (list) => ({
        owners: list.filter(m => m.role === 2),
        admins: list.filter(m => m.role === 1),
        members: list.filter(m => m.role === 0),
    });

    const onlineGrouped = groupByRole(onlineMembers);
    const offlineGrouped = groupByRole(offlineMembers);

    if (loading) {
        return (
            <aside className="w-60 bg-black/40 backdrop-blur-xl border-l border-white/10 p-4">
                <div className="animate-pulse space-y-3">
                    {[1, 2, 3].map(i => (
                        <div key={i} className="h-10 bg-white/5 rounded-lg" />
                    ))}
                </div>
            </aside>
        );
    }

    return (
        <>
            <motion.aside 
                className="w-60 flex flex-col bg-black/40 backdrop-blur-xl border-l border-white/10 shrink-0"
                initial={{ x: 50, opacity: 0 }}
                animate={{ x: 0, opacity: 1 }}
                transition={{ duration: 0.5 }}
            >
                <div className="p-4 border-b border-white/10">
                    <h2 className="text-[10px] font-bold text-white/30 uppercase tracking-widest">
                        Équipage — {members.length}
                    </h2>
                </div>

                <div className="flex-1 overflow-y-auto p-3 space-y-4">
                    
                    {onlineMembers.length > 0 && (
                        <div>
                            <h3 className="text-[10px] font-bold text-green-400/60 uppercase tracking-widest px-2 mb-2">
                                En ligne — {onlineMembers.length}
                            </h3>

                            {onlineGrouped.owners.length > 0 && (
                                <div className="mb-2">
                                    <h4 className="text-[9px] font-bold text-cyan-400/40 uppercase tracking-widest px-2 mb-1">
                                        Commandant
                                    </h4>
                                    {onlineGrouped.owners.map(member => (
                                        <MemberItem 
                                            key={member.user_id} 
                                            member={member} 
                                            currentUserId={user?.id} 
                                            online={true}
                                            onClick={() => handleUserClick(member)}
                                            roleColor={ROLES[member.role]?.color}
                                        />
                                    ))}
                                </div>
                            )}

                            {onlineGrouped.admins.length > 0 && (
                                <div className="mb-2">
                                    <h4 className="text-[9px] font-bold text-yellow-400/40 uppercase tracking-widest px-2 mb-1">
                                        Copilotes — {onlineGrouped.admins.length}
                                    </h4>
                                    {onlineGrouped.admins.map(member => (
                                        <MemberItem 
                                            key={member.user_id} 
                                            member={member} 
                                            currentUserId={user?.id} 
                                            online={true}
                                            onClick={() => handleUserClick(member)}
                                            roleColor={ROLES[member.role]?.color}
                                        />
                                    ))}
                                </div>
                            )}

                            {onlineGrouped.members.length > 0 && (
                                <div className="mb-2">
                                    <h4 className="text-[9px] font-bold text-white/20 uppercase tracking-widest px-2 mb-1">
                                        Astronautes — {onlineGrouped.members.length}
                                    </h4>
                                    {onlineGrouped.members.map(member => (
                                        <MemberItem 
                                            key={member.user_id} 
                                            member={member} 
                                            currentUserId={user?.id} 
                                            online={true}
                                            onClick={() => handleUserClick(member)}
                                            roleColor={ROLES[member.role]?.color}
                                        />
                                    ))}
                                </div>
                            )}
                        </div>
                    )}

                    {offlineMembers.length > 0 && (
                        <div>
                            <h3 className="text-[10px] font-bold text-white/20 uppercase tracking-widest px-2 mb-2">
                                Hors ligne — {offlineMembers.length}
                            </h3>

                            {offlineGrouped.owners.length > 0 && (
                                <div className="mb-2">
                                    <h4 className="text-[9px] font-bold text-cyan-400/20 uppercase tracking-widest px-2 mb-1">
                                        Commandant
                                    </h4>
                                    {offlineGrouped.owners.map(member => (
                                        <MemberItem 
                                            key={member.user_id} 
                                            member={member} 
                                            currentUserId={user?.id} 
                                            online={false}
                                            onClick={() => handleUserClick(member)}
                                            roleColor={ROLES[member.role]?.color}
                                        />
                                    ))}
                                </div>
                            )}

                            {offlineGrouped.admins.length > 0 && (
                                <div className="mb-2">
                                    <h4 className="text-[9px] font-bold text-yellow-400/20 uppercase tracking-widest px-2 mb-1">
                                        Copilotes — {offlineGrouped.admins.length}
                                    </h4>
                                    {offlineGrouped.admins.map(member => (
                                        <MemberItem 
                                            key={member.user_id} 
                                            member={member} 
                                            currentUserId={user?.id} 
                                            online={false}
                                            onClick={() => handleUserClick(member)}
                                            roleColor={ROLES[member.role]?.color}
                                        />
                                    ))}
                                </div>
                            )}

                            {offlineGrouped.members.length > 0 && (
                                <div className="mb-2">
                                    <h4 className="text-[9px] font-bold text-white/10 uppercase tracking-widest px-2 mb-1">
                                        Astronautes — {offlineGrouped.members.length}
                                    </h4>
                                    {offlineGrouped.members.map(member => (
                                        <MemberItem 
                                            key={member.user_id} 
                                            member={member} 
                                            currentUserId={user?.id} 
                                            online={false}
                                            onClick={() => handleUserClick(member)}
                                            roleColor={ROLES[member.role]?.color}
                                        />
                                    ))}
                                </div>
                            )}
                        </div>
                    )}
                </div>
            </motion.aside>

            <UserProfileModal
                isOpen={showProfileModal}
                onClose={() => setShowProfileModal(false)}
                user={selectedUser}
            />
        </>
    );
}