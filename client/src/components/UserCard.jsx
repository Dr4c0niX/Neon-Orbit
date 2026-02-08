'use client';

import { useState } from 'react';
import { motion } from 'motion/react';
import Image from 'next/image';
import { useAuth } from '@/context/AuthContext';
import { useRouter } from 'next/navigation';
import { getImageUrl } from '@/services/imageUtils';
import EditProfileModal from '@/components/EditProfileModal';
import UserProfileModal from '@/components/UserProfileModal';

export default function UserCard() {
  const { user, logout } = useAuth();
  const router = useRouter();
  const [isEditModalOpen, setIsEditModalOpen] = useState(false);
  const [isProfileModalOpen, setIsProfileModalOpen] = useState(false);

  const handleLogout = async () => {
    await logout();
    router.push('/login');
  };

  const avatarUrl = getImageUrl(user?.avatar_url);

  return (
    <>
      <motion.div 
        className="w-full bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl p-4 flex items-center justify-between shadow-2xl overflow-hidden relative shrink-0"
        initial={{ opacity: 0, x: 50 }}
        animate={{ opacity: 1, x: 0 }}
        transition={{ duration: 0.5 }}
      >
        <div className="absolute top-0 right-0 w-32 h-32 bg-cyan-500/5 rounded-full blur-3xl -z-10"></div>
        
        <div className="flex items-center gap-4 flex-1 min-w-0">
          <div 
            className="relative shrink-0 cursor-pointer group"
            onClick={() => setIsProfileModalOpen(true)}
          >
            <div className="w-16 h-16 rounded-full p-0.5 bg-gradient-to-tr from-fuchsia-500 via-cyan-500 to-indigo-500 transition-transform group-hover:scale-105">
              <div className="w-full h-full rounded-full overflow-hidden border-2 border-black relative bg-black">
                <Image 
                  src={avatarUrl}
                  alt={user?.username || 'User'} 
                  width={64} 
                  height={64} 
                  className="w-full h-full object-cover"
                  unoptimized={true}
                />
              </div>
            </div>
          </div>

          <h2 
            className="text-lg truncate pr-2 cursor-pointer hover:text-cyan-400 transition-colors"
            style={{ 
              fontFamily: "'Square Game', sans-serif",
              textShadow: "0 0 10px rgba(0, 255, 255, 0.3)"
            }}
            onClick={() => setIsProfileModalOpen(true)}
          >
            {user?.username}
          </h2>
        </div>

        <div className="flex flex-col gap-2 pl-4 border-l border-white/10 justify-center">
          <button 
            onClick={() => setIsEditModalOpen(true)}
            className="w-8 h-8 flex items-center justify-center rounded-lg bg-white/5 border border-white/10 hover:bg-cyan-500/20 hover:border-cyan-500/50 hover:text-cyan-400 transition-all" 
            title="Modifier le profil"
          >
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
              <path strokeLinecap="round" strokeLinejoin="round" d="M16.862 4.487l1.687-1.688a1.875 1.875 0 112.652 2.652L10.582 16.07a4.5 4.5 0 01-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 011.13-1.897l8.932-8.931zm0 0L19.5 7.125M18 14v4.75A2.25 2.25 0 0115.75 21H5.25A2.25 2.25 0 013 18.75V8.25A2.25 2.25 0 015.25 6H10" />
            </svg>
          </button>
          
          <button 
            onClick={handleLogout}
            className="w-8 h-8 flex items-center justify-center rounded-lg bg-red-500/10 border border-red-500/20 hover:bg-red-500/20 hover:border-red-500/50 text-red-400 transition-all" 
            title="Se déconnecter"
          >
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
              <path strokeLinecap="round" strokeLinejoin="round" d="M15.75 9V5.25A2.25 2.25 0 0013.5 3h-6a2.25 2.25 0 00-2.25 2.25v13.5A2.25 2.25 0 007.5 21h6a2.25 2.25 0 002.25-2.25V15M12 9l-3 3m0 0l3 3m-3-3h12.75" />
            </svg>
          </button>
        </div>
      </motion.div>

      <EditProfileModal 
        isOpen={isEditModalOpen}
        onClose={() => setIsEditModalOpen(false)}
      />

      <UserProfileModal
        isOpen={isProfileModalOpen}
        onClose={() => setIsProfileModalOpen(false)}
        user={user}
      />
    </>
  );
}