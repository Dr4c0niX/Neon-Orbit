import { useState } from 'react';
import Image from 'next/image';
import { serversApi } from '@/services/api';
import { getImageUrl } from '@/services/imageUtils';

export default function ServerEditForm({ server, isOwner, onUpdate }) {
    const [serverName, setServerName] = useState(server?.name || '');
    const [iconFile, setIconFile] = useState(null);
    const [iconPreview, setIconPreview] = useState(null);
    const [isLoading, setIsLoading] = useState(false);
    const [message, setMessage] = useState(null);

    const handleIconChange = (e) => {
        const file = e.target.files[0];
        if (file) {
            setIconFile(file);
            const reader = new FileReader();
            reader.onloadend = () => setIconPreview(reader.result);
            reader.readAsDataURL(file);
        }
    };

    const handleSubmit = async (e) => {
        e.preventDefault();
        if (!isOwner) return;

        setIsLoading(true);
        setMessage(null);

        try {
            await serversApi.update(server.id, {
                name: serverName,
                icon: iconFile
            });
            
            setMessage({ type: 'success', text: 'Serveur mis à jour avec succès!' });
            setIconFile(null);
            
            if (onUpdate) {
                onUpdate();
            }
        } catch (error) {
            console.error("Update failed", error);
            setMessage({ type: 'error', text: error.response?.data?.error || 'Erreur lors de la mise à jour' });
        } finally {
            setIsLoading(false);
        }
    };

    const hasChanges = serverName !== server?.name || iconFile !== null;

    return (
        <div className="space-y-6">
            {!isOwner && (
                <div className="bg-yellow-500/10 border border-yellow-500/20 rounded-lg p-4 text-yellow-400/80 text-sm">
                    <span className="font-bold">Lecture seule</span>
                    <p className="mt-1 text-yellow-400/60">Seul le propriétaire peut modifier les paramètres du serveur.</p>
                </div>
            )}

            <form onSubmit={handleSubmit} className="space-y-6">
                <div>
                    <label className="block text-xs font-bold text-white/40 uppercase tracking-widest mb-3">
                        Icône du serveur
                    </label>
                    <div className="flex flex-col sm:flex-row items-center sm:items-start gap-4">
                        <label className={`relative w-20 h-20 group shrink-0 ${isOwner ? 'cursor-pointer' : 'cursor-not-allowed'}`}>
                            {isOwner && (
                                <input 
                                    type="file" 
                                    className="hidden" 
                                    accept="image/*" 
                                    onChange={handleIconChange}
                                />
                            )}
                            <div className="w-full h-full rounded-xl overflow-hidden border-2 border-white/10 border-dashed group-hover:border-cyan-500/50 transition-colors">
                                <Image 
                                    src={iconPreview || getImageUrl(server?.icon_url)}
                                    alt="Server icon"
                                    width={80}
                                    height={80}
                                    className={`w-full h-full object-cover transition-opacity ${isOwner ? 'group-hover:opacity-50' : ''}`}
                                    unoptimized
                                />
                            </div>
                            {isOwner && (
                                <div className="absolute inset-0 flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity">
                                    <div className="bg-black/60 rounded-full p-2">
                                        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5 text-white">
                                            <path strokeLinecap="round" strokeLinejoin="round" d="M6.827 6.175A2.31 2.31 0 015.186 7.23c-.38.054-.757.112-1.134.175C2.999 7.58 2.25 8.507 2.25 9.574V18a2.25 2.25 0 002.25 2.25h15A2.25 2.25 0 0021.75 18V9.574c0-1.067-.75-1.994-1.802-2.169a47.865 47.865 0 00-1.134-.175 2.31 2.31 0 01-1.64-1.055l-.822-1.316a2.192 2.192 0 00-1.736-1.039 48.774 48.774 0 00-5.232 0 2.192 2.192 0 00-1.736 1.039l-.821 1.316z" />
                                            <path strokeLinecap="round" strokeLinejoin="round" d="M16.5 12.75a4.5 4.5 0 11-9 0 4.5 4.5 0 019 0zM18.75 10.5h.008v.008h-.008V10.5z" />
                                        </svg>
                                    </div>
                                </div>
                            )}
                        </label>
                        <div className="text-sm text-white/40">
                            <p>Formats supportés: JPG, PNG, WEBP, GIF</p>
                        </div>
                    </div>
                </div>

                <div>
                    <label className="block text-xs font-bold text-white/40 uppercase tracking-widest mb-2">
                        Nom du serveur
                    </label>
                    <input 
                        type="text"
                        value={serverName}
                        onChange={(e) => setServerName(e.target.value)}
                        disabled={!isOwner}
                        className="w-full bg-white/5 border border-white/10 rounded-lg px-4 py-3 text-white placeholder-white/30 focus:outline-none focus:border-cyan-500/50 focus:bg-cyan-500/5 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                        placeholder="Nom de votre serveur"
                    />
                </div>

                {message && (
                    <div className={`p-3 rounded-lg text-sm ${
                        message.type === 'success' 
                            ? 'bg-green-500/10 border border-green-500/20 text-green-400' 
                            : 'bg-red-500/10 border border-red-500/20 text-red-400'
                    }`}>
                        {message.text}
                    </div>
                )}

                {isOwner && (
                    <div className="flex justify-end pt-4">
                        <button
                            type="submit"
                            disabled={isLoading || !hasChanges}
                            className="w-full sm:w-auto px-6 py-3 sm:py-2 bg-cyan-500/20 text-cyan-400 rounded-lg hover:bg-cyan-500/30 transition-all font-medium"
                        >
                            {isLoading ? (
                                <span className="flex items-center gap-2">
                                    <svg className="animate-spin h-4 w-4" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                                        <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                                        <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                                    </svg>
                                    Sauvegarde...
                                </span>
                            ) : 'Sauvegarder'}
                        </button>
                    </div>
                )}
            </form>
        </div>
    );
}