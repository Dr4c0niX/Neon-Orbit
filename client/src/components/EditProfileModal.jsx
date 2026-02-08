import { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import Image from 'next/image';
import Input from '@/components/Input';
import Button from '@/components/Button';
import { useAuth } from '@/context/AuthContext';
import { getImageUrl } from '@/services/imageUtils';
import { linksApi } from '@/services/api';

export default function EditProfileModal({ isOpen, onClose }) {
  const { user, updateProfile, updateAvatar } = useAuth();
  
  const [username, setUsername] = useState('');
  const [biography, setBiography] = useState('');
  const [code, setCode] = useState('');
  const [avatarFile, setAvatarFile] = useState(null);
  const [avatarPreview, setAvatarPreview] = useState(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState(false);

  useEffect(() => {
    if (user && isOpen) {
      setUsername(user.username || '');
      setBiography(user.biography || '');
      
      if (user.link_id) {
        setCode(''); 
        linksApi.getCode(user.link_id)
            .then(fetchedCode => setCode(fetchedCode))
            .catch(err => {
                console.error("Impossible de récupérer le code d'invitation", err);
                setCode('');
            });
      } else {
        setCode('');
      }

      setAvatarPreview(null);
      setAvatarFile(null);
      setError('');
      setSuccess(false);
    }
  }, [user, isOpen]);

  const handleAvatarChange = (e) => {
    const file = e.target.files[0];
    if (file) {
      setAvatarFile(file);
      const reader = new FileReader();
      reader.onloadend = () => {
        setAvatarPreview(reader.result);
      };
      reader.readAsDataURL(file);
    }
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setError('');
    setSuccess(false);
    setIsLoading(true);

    try {
      if (avatarFile) {
        await updateAvatar(avatarFile);
      }

      const updates = {};
      if (username !== user.username) updates.username = username;
      if (biography !== (user.biography || '')) updates.biography = biography;
      if (code) updates.code = code;

      if (Object.keys(updates).length > 0) {
        await updateProfile(updates);
      }

      setSuccess(true);
      setTimeout(() => {
        onClose();
      }, 1500);

    } catch (err) {
      console.error(err);
      const serverError = err.response?.data?.error;
      
      if (serverError === "Username already exists") {
        setError("Ce nom d'utilisateur est déjà pris");
      } else if (serverError === "Invalid invitation code") {
        setError("Code d'invitation invalide");
      } else {
        setError("Erreur lors de la mise à jour du profil");
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <AnimatePresence>
      {isOpen && (
        <>
          <motion.div
            className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={onClose}
          />

          <motion.div
            className="fixed inset-0 flex items-end sm:items-center justify-center z-50 p-0 sm:p-4 pointer-events-none"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 20 }}
          >
            <div 
              className="bg-black/90 backdrop-blur-xl border border-white/10 rounded-t-2xl sm:rounded-2xl p-6 sm:p-8 max-w-md w-full pointer-events-auto shadow-2xl max-h-[90vh] overflow-y-auto"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="sm:hidden w-full flex justify-center mb-3">
                <div className="w-12 h-1.5 bg-white/10 rounded-full"></div>
              </div>

              <div className="flex justify-between items-center mb-6">
                <h2 
                  className="text-2xl text-cyan-400 font-bold"
                  style={{ 
                    fontFamily: "'Square Game', sans-serif",
                  }}
                >
                  Modifier le profil
                </h2>
                <button
                  onClick={onClose}
                  className="text-white/50 hover:text-white transition-colors"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6">
                    <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>

              {error && (
                <motion.div 
                  className="mb-4 p-3 bg-red-500/20 border border-red-500/50 rounded-lg text-red-400 text-sm text-center"
                  initial={{ opacity: 0, scale: 0.9 }}
                  animate={{ opacity: 1, scale: 1 }}
                >
                  {error}
                </motion.div>
              )}

              {success && (
                <motion.div 
                  className="mb-4 p-3 bg-green-500/20 border border-green-500/50 rounded-lg text-green-400 text-sm text-center"
                  initial={{ opacity: 0, scale: 0.9 }}
                  animate={{ opacity: 1, scale: 1 }}
                >
                  Profil mis à jour avec succès
                </motion.div>
              )}

              <form onSubmit={handleSubmit} className="space-y-6">
                <div className="flex flex-col items-center space-y-4">
                  <input 
                    type="file" 
                    id="avatar-edit" 
                    accept="image/*" 
                    onChange={handleAvatarChange} 
                    className="hidden" 
                  />
                  <label 
                    htmlFor="avatar-edit" 
                    className="w-20 h-20 sm:w-28 sm:h-28 rounded-full overflow-hidden border-2 border-cyan-500/50 cursor-pointer hover:border-cyan-500 transition-all group relative"
                  >
                    <Image 
                      src={avatarPreview || getImageUrl(user?.avatar_url)} 
                      alt="Avatar preview" 
                      width={112} 
                      height={112} 
                      className="w-full h-full object-cover"
                      unoptimized={true}
                    />
                    <div className="absolute inset-0 bg-black/50 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                      <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-8 h-8 text-cyan-400">
                        <path strokeLinecap="round" strokeLinejoin="round" d="M6.827 6.175A2.31 2.31 0 015.186 7.23c-.38.054-.757.112-1.134.175C2.999 7.58 2.25 8.507 2.25 9.574V18a2.25 2.25 0 002.25 2.25h15A2.25 2.25 0 0021.75 18V9.574c0-1.067-.75-1.994-1.802-2.169a47.865 47.865 0 00-1.134-.175 2.31 2.31 0 01-1.64-1.055l-.822-1.316a2.192 2.192 0 00-1.736-1.039 48.774 48.774 0 00-5.232 0 2.192 2.192 0 00-1.736 1.039l-.821 1.316z" />
                        <path strokeLinecap="round" strokeLinejoin="round" d="M16.5 12.75a4.5 4.5 0 11-9 0 4.5 4.5 0 019 0zM18.75 10.5h.008v.008h-.008V10.5z" />
                      </svg>
                    </div>
                  </label>
                  <p className="text-xs text-white/30 mt-1 sm:mt-0">Cliquez pour changer l'avatar</p>
                </div>

                <Input 
                  label="Nom d'utilisateur" 
                  type="text" 
                  placeholder="neonorbit67" 
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  required
                />

                <Input 
                  label="Code d'invitation (Optionnel)" 
                  type="text" 
                  placeholder="CODE123" 
                  value={code}
                  onChange={(e) => setCode(e.target.value)}
                />

                <div className="w-full text-left">
                  <label className="block text-sm font-bold tracking-widest uppercase mb-2 text-cyan-400">
                    Biographie (Optionnelle)
                  </label>
                  <textarea
                    placeholder="Dites quelque chose sur vous..."
                    value={biography}
                    onChange={(e) => setBiography(e.target.value)}
                    className="w-full px-4 py-3 bg-white/5 border border-white/10 rounded-lg text-white placeholder-white/30 backdrop-blur-md focus:outline-none focus:border-cyan-500/50 focus:bg-cyan-500/5 transition-all resize-none h-24"
                  />
                </div>

                <div className="flex flex-col sm:flex-row gap-3">
                  <Button 
                    type="button" 
                    variant="secondary" 
                    onClick={onClose}
                    className="w-full sm:flex-1"
                  >
                    Annuler
                  </Button>
                  <Button 
                    type="submit" 
                    variant="primary" 
                    disabled={isLoading}
                    className="w-full sm:flex-1"
                  >
                    {isLoading ? 'Enregistrement...' : 'Enregistrer'}
                  </Button>
                </div>
              </form>
            </div>
          </motion.div>
        </>
      )}
    </AnimatePresence>
  );
}