import Image from 'next/image';
import { getImageUrl } from '@/services/imageUtils';

export default function MemberItem({ member, currentUserId, online, onClick, roleColor }) {
    const isCurrentUser = member.user_id === currentUserId;
    
    return (
        <div 
            className={`flex items-center gap-2 px-2 py-1.5 rounded-lg hover:bg-white/5 transition-colors cursor-pointer ${isCurrentUser ? 'bg-white/5' : ''} ${!online ? 'opacity-40' : ''}`}
            onClick={onClick}
        >
            <div className="relative">
                <div className={`w-8 h-8 rounded-full overflow-hidden border border-white/10 ${!online ? 'grayscale' : ''}`}>
                    <Image
                        src={getImageUrl(member.avatar_url || '/chat-assets/user_avatar/default.png')}
                        alt={member.username || 'User'}
                        width={32}
                        height={32}
                        className="w-full h-full object-cover"
                        unoptimized
                    />
                </div>
                <div className={`absolute -bottom-0.5 -right-0.5 w-3 h-3 rounded-full border-2 border-[#0a0a0f] ${
                    online ? 'bg-green-500' : 'bg-gray-500'
                }`} />
            </div>
            <div className="flex-1 min-w-0">
                <span className={`text-sm truncate block ${roleColor || 'text-white/60'}`}>
                    {member.username || 'Utilisateur'}
                </span>
            </div>
        </div>
    );
}