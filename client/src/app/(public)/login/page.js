'use client';

import { useState, useEffect } from 'react';
import { motion } from 'motion/react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import Input from '@/components/Input';
import Button from '@/components/Button';
import { useAuth } from '@/context/AuthContext';

export default function Login() {
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [isLoading, setIsLoading] = useState(false);  
  const { login, user, loading } = useAuth();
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

  const handleSubmit = async (e) => {
    e.preventDefault();
    setError('');
    setIsLoading(true);

    try {
      await login(email, password);
      router.push('/home');
    } catch (err) {
      const serverError = err.response?.data?.error;

      if (serverError === "Account not found") {
        setError("Aucun compte associé à cet email");
      } else if (serverError === "Invalid password") {
        setError("Mot de passe incorrect");
      } else {
        setError("Email ou mot de passe incorrect");
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <main className="w-full h-full relative">      
      <div className="absolute inset-0 flex items-center justify-center z-10 px-4">
        <motion.div
          className="w-full max-w-md"
          initial={{ opacity: 0, y: 50 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8 }}
        >
          <div className="bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl p-8 shadow-2xl">
            <motion.div
              className="text-center mb-8"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              transition={{ delay: 0.2 }}
            >
              <Link href="/">
                <div 
                  className="w-16 h-16 mx-auto mb-4 bg-gradient-to-r from-fuchsia-500 via-cyan-500 to-indigo-500 cursor-pointer"
                  style={{
                    maskImage: "url('/logo.png')",
                    WebkitMaskImage: "url('/logo.png')",
                    maskSize: "contain",
                    WebkitMaskSize: "contain",
                    maskRepeat: "no-repeat",
                    WebkitMaskRepeat: "no-repeat",
                    filter: "drop-shadow(0 0 10px rgba(0, 255, 255, 0.5))"
                  }}
                />
              </Link>
              <h1 
                className="text-4xl mb-2"
                style={{ 
                  fontFamily: "'Square Game', sans-serif",
                  backgroundImage: "linear-gradient(90deg, #ff00ff, #00ffff, #9d00ff)",
                  backgroundClip: "text",
                  WebkitBackgroundClip: "text",
                  WebkitTextFillColor: "transparent",
                }}
              >
                Connexion
              </h1>
              <p className="text-white/50 text-sm">Connectez-vous à votre orbite</p>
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

            <motion.form
              onSubmit={handleSubmit}
              className="space-y-6"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              transition={{ delay: 0.4 }}
            >
              <Input
                label="Email"
                type="email"
                placeholder="votre@email.com"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
              />

              <Input
                label="Mot de passe"
                type="password"
                placeholder="••••••••"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
              />

              <Button type="submit" variant="primary" disabled={isLoading}>
                {isLoading ? 'Connexion...' : 'Se connecter'}
              </Button>

              <div className="text-center text-sm text-white/50">
                Pas encore de compte ?{' '}
                <Link href="/register" className="text-cyan-400 hover:text-cyan-300 transition-colors">
                  S'inscrire
                </Link>
              </div>
            </motion.form>
          </div>
        </motion.div>
      </div>
    </main>
  );
}