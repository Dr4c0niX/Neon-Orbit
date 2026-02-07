'use client';

import { useState, useEffect } from 'react';
import { motion } from 'motion/react';
import Link from 'next/link';
import Image from 'next/image';
import { useRouter } from 'next/navigation';
import Input from '@/components/Input';
import Button from '@/components/Button';
import { useAuth } from '@/context/AuthContext';

export default function Register() {
  const [email, setEmail] = useState('');
  const [username, setUsername] = useState('');
  const [biography, setBiography] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [avatar_url, setAvatarUrl] = useState(null);
  const [avatarPreview, setAvatarPreview] = useState(null);
  const [error, setError] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const { register, user, loading } = useAuth();
  const router = useRouter();

  // Redirection si déjà connecté
  useEffect(() => {
    if (!loading && user) {
      router.push('/home');
    }
  }, [user, loading, router]);

  if (loading || user) {
    return (
      <div className="w-full h-full flex items-center justify-center bg-black z-50">
        <div className="w-12 h-12 border-4 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin"></div>
      </div>
    );
  }

  const handleAvatarChange = (e) => {
    const file = e.target.files[0];
    if (file) {
      setAvatarUrl(file);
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

    if (password !== confirmPassword) {
      setError('Les mots de passe ne correspondent pas');
      return;
    }

    if (password.length < 6) {
      setError('Le mot de passe doit contenir au moins 6 caractères');
      return;
    }

    setIsLoading(true);

    try {
      await register(email, username, password, avatar_url, biography);
      router.push('/home');
    } catch (err) {
      const serverError = err.response?.data?.error;
      
      if (serverError === "Username already exists") {
        setError("Ce nom d'utilisateur est déjà pris");
      } else if (serverError === "Email already exists") {
        setError("Cet email est déjà pris");
      } else {
        setError("Une erreur est survenue lors de l'inscription");
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <main className="w-full h-full relative overflow-auto">      
      <div className="absolute inset-0 flex items-center justify-center z-10 px-4 py-10 min-h-screen">
        <motion.div
          className="w-full max-w-md my-auto"
          initial={{ opacity: 0, y: 50 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8 }}
        >
          <div className="bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl p-8 shadow-2xl">
            <motion.div className="text-center mb-8" initial={{opacity: 0}} animate={{opacity: 1}} transition={{delay: 0.2}}>
              <Link href="/">
                <div className="w-16 h-16 mx-auto mb-4 bg-gradient-to-r from-fuchsia-500 via-cyan-500 to-indigo-500 cursor-pointer" style={{maskImage: "url('/logo.png')", WebkitMaskImage: "url('/logo.png')", maskSize: "contain", WebkitMaskSize: "contain", maskRepeat: "no-repeat", WebkitMaskRepeat: "no-repeat", filter: "drop-shadow(0 0 10px rgba(0, 255, 255, 0.5))"}} />
              </Link>
              <h1 className="text-4xl mb-2" style={{fontFamily: "'Square Game', sans-serif", backgroundImage: "linear-gradient(90deg, #ff00ff, #00ffff, #9d00ff)", backgroundClip: "text", WebkitBackgroundClip: "text", WebkitTextFillColor: "transparent"}}>Inscription</h1>
              <p className="text-white/50 text-sm">Rejoignez votre orbite</p>
            </motion.div>

            {error && (
              <motion.div 
                className="mb-4 p-3 bg-red-500/20 border border-red-500/50 rounded-lg text-red-400 text-sm text-center"
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
              >
                {error}
              </motion.div>
            )}

            <motion.form onSubmit={handleSubmit} className="space-y-6" initial={{opacity: 0}} animate={{opacity: 1}} transition={{delay: 0.4}}>
              <div className="flex flex-col items-center space-y-4">
                <input type="file" id="avatar-upload" accept="image/*" onChange={handleAvatarChange} className="hidden" />
                <label htmlFor="avatar-upload" className="w-28 h-28 rounded-full bg-white/5 border border-white/10 overflow-hidden flex items-center justify-center cursor-pointer hover:scale-110 transition-transform duration-300 group">
                  {avatarPreview ? (
                    <Image src={avatarPreview} alt="Avatar preview" width={112} height={112} className="w-full h-full object-cover" />
                  ) : (
                    <div className="flex flex-col items-center text-white/20 group-hover:text-cyan-400 transition-colors">
                      <span className="text-2xl">+</span>
                    </div>
                  )}
                </label>

                <div className="text-center">
                  <label htmlFor="avatar-upload" className="block text-sm font-bold tracking-widest uppercase text-cyan-400 hover:text-cyan-300 cursor-pointer transition-colors">
                    Ajouter une photo de profil
                  </label>
                  <p className="text-xs text-white/30 mt-1 max-w-[280px] leading-tight">
                    Facultatif - Une photo par défaut sera utilisée si aucune photo n'est choisie
                  </p>
                </div>
              </div>

              <Input label="Email" type="email" placeholder="votre@email.com" value={email} onChange={(e) => setEmail(e.target.value)} required />
              <Input label="Nom d'utilisateur" type="text" placeholder="neonorbit67" value={username} onChange={(e) => setUsername(e.target.value)} required />
              
              <div className="w-full text-left">
                <label className="block text-sm font-bold tracking-widest uppercase mb-2 text-cyan-400">
                  Biographie (facultatif)
                </label>
                <textarea
                  placeholder="Dites quelque chose sur vous..."
                  value={biography}
                  onChange={(e) => setBiography(e.target.value)}
                  className="w-full px-4 py-3 bg-white/5 border border-white/10 rounded-lg text-white placeholder-white/30 backdrop-blur-md focus:outline-none focus:border-cyan-500/50 focus:bg-cyan-500/5 transition-all resize-none h-24"
                />
              </div>

              <Input label="Mot de passe" type="password" placeholder="••••••••" value={password} onChange={(e) => setPassword(e.target.value)} required />
              <Input label="Confirmer le mot de passe" type="password" placeholder="••••••••" value={confirmPassword} onChange={(e) => setConfirmPassword(e.target.value)} required />
              
              <Button type="submit" variant="primary" disabled={isLoading}>
                {isLoading ? 'Création...' : 'Créer mon compte'}
              </Button>
              
              <div className="text-center text-sm text-white/50">Déjà un compte ? <Link href="/login" className="text-cyan-400 hover:text-cyan-300 transition-colors">Se connecter</Link></div>
            </motion.form>
          </div>
        </motion.div>
      </div>
    </main>
  );
}