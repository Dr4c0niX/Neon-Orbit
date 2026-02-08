'use client';

import { useState } from 'react';
import { motion } from 'motion/react';
import Image from 'next/image';
import Input from '@/components/Input';
import Button from '@/components/Button';
import { serversApi } from '@/services/api';
import { useWebSocket } from '@/context/WebSocketContext';

export default function CreateServerCard({ onCreated }) {
  const [serverName, setServerName] = useState('');
  const [iconFile, setIconFile] = useState(null);
  const [iconPreview, setIconPreview] = useState(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState(false);
  const { reconnect } = useWebSocket();

  const handleIconChange = (e) => {
    const file = e.target.files[0];
    if (file) {
      setIconFile(file);
      const reader = new FileReader();
      reader.onloadend = () => {
        setIconPreview(reader.result);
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
      await serversApi.create({
        name: serverName,
        icon: iconFile
      });
      
      reconnect();

      setSuccess(true);
      setServerName('');
      setIconFile(null);
      setIconPreview(null);
      
      if (onCreated) onCreated();

      setTimeout(() => setSuccess(false), 3000);

    } catch (err) {
      console.error(err);
      setError(err.response?.data?.error || "Erreur lors de la création");
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <motion.div 
      className="flex-1 w-full bg-black/40 backdrop-blur-xl border border-white/10 rounded-2xl p-6 flex flex-col shadow-2xl overflow-hidden relative"
      initial={{ opacity: 0, x: 50 }}
      animate={{ opacity: 1, x: 0 }}
      transition={{ duration: 0.5, delay: 0.2 }}
    >
      <h3 className="text-md text-white/50 mb-6 uppercase tracking-widest font-bold">Nouvelle Planète</h3>

      <form onSubmit={handleSubmit} className="flex flex-col flex-1 gap-4">
        
        <div className="flex justify-center mb-2">
          <input type="file" id="server-icon" accept="image/*" onChange={handleIconChange} className="hidden" />
          <label 
            htmlFor="server-icon" 
            className="w-16 h-16 rounded-2xl bg-white/5 border border-white/10 overflow-hidden flex items-center justify-center cursor-pointer hover:border-cyan-500/50 hover:bg-white/10 transition-all group"
          >
            {iconPreview ? (
              <Image src={iconPreview} alt="Server preview" width={64} height={64} className="w-full h-full object-cover" />
            ) : (
              <div className="flex items-center text-white/20 group-hover:text-cyan-400 transition-colors">
                <span className="text-3xl">+</span>
              </div>
            )}
          </label>
        </div>

        <div className="mb-auto">
          <Input 
            label="Nom du serveur" 
            placeholder="Ex: Terre" 
            value={serverName}
            onChange={(e) => setServerName(e.target.value)}
            required
          />
        </div>

        {error ? (
          <motion.div 
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            className="w-full p-3 bg-red-500/20 border border-red-500/50 rounded-lg text-red-400 text-sm text-center font-medium"
          >
            {error}
          </motion.div>
        ) : success ? (
          <motion.div 
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            className="w-full p-3 bg-green-500/20 border border-green-500/50 rounded-lg text-green-400 text-sm text-center font-medium"
          >
            Planète créée avec succès
          </motion.div>
        ) : (
          <Button type="submit" variant="primary" disabled={isLoading}>
            {isLoading ? 'Création en cours...' : 'Créer'}
          </Button>
        )}
      </form>
    </motion.div>
  );
}