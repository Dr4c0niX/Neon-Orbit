'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { motion } from 'motion/react';
import Input from '@/components/Input';
import Button from '@/components/Button';
import { linksApi } from '@/services/api';
import { useWebSocket } from '@/context/WebSocketContext';

export default function JoinServerCard() {
  const router = useRouter();
  const [inviteCode, setInviteCode] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState(null);
  const [success, setSuccess] = useState(null);
  const { reconnect } = useWebSocket();

  const handleJoin = async (e) => {
    e.preventDefault();
    
    if (!inviteCode.trim()) {
      setError('Veuillez entrer un code d\'invitation');
      return;
    }

    setIsLoading(true);
    setError(null);
    setSuccess(null);

    try {
      const result = await linksApi.joinWithCode(inviteCode.trim().toUpperCase());
      
      reconnect();

      setSuccess('Vous avez rejoint le serveur !');
      setInviteCode('');
      
      setTimeout(() => {
        router.push(`/server/${result.server_id}`);
      }, 1000);
    } catch (err) {
      console.error('Erreur join:', err);
      
      if (err.response?.status === 404) {
        setError('Code d\'invitation invalide ou expiré');
      } else if (err.response?.status === 409) {
        setError('Vous êtes déjà membre de ce serveur');
      } else {
        setError('Une erreur est survenue');
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <motion.div 
      className="w-full bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl p-5 shadow-2xl relative overflow-hidden"
      initial={{ opacity: 0, x: 50 }}
      animate={{ opacity: 1, x: 0 }}
      transition={{ duration: 0.5, delay: 0.1 }}
    >
      <div className="absolute top-0 right-0 w-24 h-24 bg-green-500/5 rounded-full blur-2xl -z-10"></div>

      <h3 className="text-sm text-white/50 mb-4 uppercase tracking-widest font-bold">Rejoindre une Planète</h3>

      <form onSubmit={handleJoin} className="flex flex-col gap-3">
        <Input 
          placeholder="Code d'invitation (ex: A3F7K2P9)" 
          value={inviteCode}
          onChange={(e) => {
            setInviteCode(e.target.value.toUpperCase());
            setError(null);
            setSuccess(null);
          }}
          required
        />
        
        {error && (
          <motion.p 
            initial={{ opacity: 0, y: -5 }}
            animate={{ opacity: 1, y: 0 }}
            className="text-red-400 text-xs"
          >
            {error}
          </motion.p>
        )}
        {success && (
          <motion.p 
            initial={{ opacity: 0, y: -5 }}
            animate={{ opacity: 1, y: 0 }}
            className="text-green-400 text-xs"
          >
            {success}
          </motion.p>
        )}

        <Button 
          type="submit" 
          variant="secondary" 
          className="py-3 text-sm"
          disabled={isLoading || !inviteCode.trim()}
        >
          {isLoading ? (
            <span className="flex items-center justify-center gap-2">
              <svg className="animate-spin h-4 w-4" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
              </svg>
              Connexion...
            </span>
          ) : 'Rejoindre'}
        </Button>
      </form>
    </motion.div>
  );
}