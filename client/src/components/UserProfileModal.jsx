import { useState, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { motion, AnimatePresence } from 'motion/react';
import Image from 'next/image';
import { getImageUrl } from '@/services/imageUtils';
import { linksApi, authApi } from '@/services/api';

export default function UserProfileModal({ isOpen, onClose, user: initialUser }) {
  const [fullUser, setFullUser] = useState(null);
  const [serverCode, setServerCode] = useState(null);
  const [isLoading, setIsLoading] = useState(false);
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    setMounted(true);
  }, []);

  useEffect(() => {
    if (initialUser && isOpen) {
      const loadProfile = async () => {
        setIsLoading(true);
        try {
          const data = await authApi.getUserProfile(initialUser.id);
          setFullUser(data);

          if (data.link_id) {
            const code = await linksApi.getCode(data.link_id);
            setServerCode(code);
          }
        } catch (err) {
          console.error("Erreur chargement profil modal", err);
          setFullUser(initialUser);
        } finally {
          setIsLoading(false);
        }
      };

      loadProfile();
    } else {
      setFullUser(null);
      setServerCode(null);
    }
  }, [initialUser, isOpen]);

  const displayUser = fullUser || initialUser;

  if (!displayUser || !mounted) return null;

  const modalContent = (
    <AnimatePresence>
      {isOpen && (
        <>
          <motion.div
            className="fixed inset-0 bg-black/60 backdrop-blur-sm z-[100]"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={onClose}
          />

          <motion.div
            className="fixed inset-0 flex items-center justify-center z-[101] p-4 pointer-events-none"
            initial={{ opacity: 0, scale: 0.9, y: 20 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.9, y: 20 }}
          >
            <div className="bg-black/90 backdrop-blur-xl border border-white/10 rounded-2xl p-6 sm:p-8 max-w-md w-full pointer-events-auto shadow-2xl overflow-y-auto max-h-[90vh]">
              
              {isLoading && !fullUser ? (
                <div className="flex flex-col items-center py-12">
                    <div className="w-10 h-10 border-4 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin mb-4"></div>
                    <p className="text-cyan-400 text-xs tracking-widest uppercase">Initialisation...</p>
                </div>
              ) : (
                <>
                  <div className="flex justify-end mb-4">
                    <button
                      onClick={onClose}
                      className="text-white/50 hover:text-white transition-colors"
                    >
                      <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6">
                        <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
                      </svg>
                    </button>
                  </div>

                  <div className="flex flex-col items-center mb-6">
                    <div className="w-24 h-24 sm:w-32 sm:h-32 rounded-full p-1 bg-gradient-to-tr from-fuchsia-500 via-cyan-500 to-indigo-500 mb-4">
                      <div className="w-full h-full rounded-full overflow-hidden border-2 border-black relative bg-black">
                        <Image 
                          src={getImageUrl(displayUser.avatar_url || '/chat-assets/user_avatar/default.png')} 
                          alt={displayUser.username} 
                          width={128} height={128} className="w-full h-full object-cover" unoptimized
                        />
                      </div>
                    </div>
                    <h2 className="text-2xl sm:text-3xl mb-2 font-['Square_Game'] text-transparent bg-clip-text bg-gradient-to-r from-fuchsia-500 via-cyan-500 to-indigo-500 uppercase tracking-tighter text-center">
                      {displayUser.username}
                    </h2>
                  </div>

                  {displayUser.biography && (
                    <div className="mb-6 text-center sm:text-left">
                      <label className="block text-[10px] font-bold tracking-[0.2em] uppercase mb-2 text-cyan-400/70">Biographie</label>
                      <div className="px-4 py-3 bg-white/5 border border-white/10 rounded-lg text-white/70 text-sm">
                        {displayUser.biography}
                      </div>
                    </div>
                  )}

                  {serverCode && (
                    <div className="text-center sm:text-left">
                      <label className="block text-[10px] font-bold tracking-[0.2em] uppercase mb-2 text-cyan-400/70">Planète préferée</label>
                      <div className="px-4 py-3 bg-white/5 border border-white/10 rounded-lg">
                        <div className="flex items-center justify-between">
                          <span className="text-white/70 font-mono text-base sm:text-lg">{serverCode}</span>
                          <button onClick={() => navigator.clipboard.writeText(serverCode)} className="text-white/30 hover:text-white transition-colors">
                            <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 012-2h2a2 2 0 012 2m0 0h2a2 2 0 012 2v3m2 4H10m0 0l3-3m-3 3l3 3" /></svg>
                          </button>
                        </div>
                      </div>
                    </div>
                  )}
                </>
              )}
            </div>
          </motion.div>
        </>
      )}
    </AnimatePresence>
  );

  // créer le modal a la fin du body pour qu'il se centre correctement et ne soit pas affecté par les styles parents
  return createPortal(modalContent, document.body);
}