import { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { linksApi } from '@/services/api';

export default function InviteManagement({ serverId, userRole }) {
    const [links, setLinks] = useState([]);
    const [isLoading, setIsLoading] = useState(true);
    const [isCreating, setIsCreating] = useState(false);
    const [copiedId, setCopiedId] = useState(null);
    const [error, setError] = useState(null);

    const isAdmin = userRole >= 1;

    const fetchLinks = async () => {
        if (!isAdmin) return;
        
        try {
            setIsLoading(true);
            const data = await linksApi.list(serverId);
            setLinks(data || []);
        } catch (err) {
            console.error('Erreur chargement liens:', err);
            setError('Impossible de charger les liens d\'invitation');
        } finally {
            setIsLoading(false);
        }
    };

    useEffect(() => {
        fetchLinks();
    }, [serverId, isAdmin]);

    const handleCreateLink = async () => {
        setIsCreating(true);
        setError(null);
        
        try {
            const newLink = await linksApi.create(serverId);
            setLinks(prev => [...prev, newLink]);
        } catch (err) {
            console.error('Erreur création lien:', err);
            setError('Impossible de créer le lien d\'invitation');
        } finally {
            setIsCreating(false);
        }
    };

    const handleDeleteLink = async (linkId) => {
        if (!confirm('Supprimer ce lien d\'invitation ?')) return;
        
        try {
            await linksApi.delete(linkId);
            setLinks(prev => prev.filter(l => l.id !== linkId));
        } catch (err) {
            console.error('Erreur suppression:', err);
            setError('Impossible de supprimer le lien');
        }
    };

    const handleRegenerateLink = async (linkId) => {
        try {
            const updatedLink = await linksApi.regenerate(linkId);
            setLinks(prev => prev.map(l => l.id === linkId ? updatedLink : l));
        } catch (err) {
            console.error('Erreur régénération:', err);
            setError('Impossible de régénérer le code');
        }
    };

    const copyToClipboard = async (code, linkId) => {
        try {
            await navigator.clipboard.writeText(code);
            setCopiedId(linkId);
            setTimeout(() => setCopiedId(null), 2000);
        } catch (err) {
            console.error('Erreur copie:', err);
        }
    };

    if (!isAdmin) {
        return (
            <div className="bg-yellow-500/10 border border-yellow-500/20 rounded-lg p-4 text-yellow-400/80 text-sm">
                <span className="font-bold">Accès restreint</span>
                <p className="mt-1 text-yellow-400/60">
                    Seuls les administrateurs et le propriétaire peuvent gérer les invitations.
                </p>
            </div>
        );
    }

    if (isLoading) {
        return (
            <div className="flex items-center justify-center py-8">
                <div className="w-8 h-8 border-2 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin"></div>
            </div>
        );
    }

    return (
        <div className="space-y-6">
            <div className="flex items-center justify-between">
                <div>
                    <h3 className="text-white font-medium">Liens d'invitation</h3>
                    <p className="text-white/40 text-sm mt-1">
                        Créez des codes pour inviter de nouveaux membres
                    </p>
                </div>
                <button
                    onClick={handleCreateLink}
                    disabled={isCreating}
                    className="flex items-center gap-2 px-4 py-2 bg-cyan-500/20 text-cyan-400 rounded-lg hover:bg-cyan-500/30 transition-colors disabled:opacity-50 text-sm font-medium"
                >
                    {isCreating ? (
                        <>
                            <svg className="animate-spin h-4 w-4" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                                <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                                <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                            </svg>
                            Création...
                        </>
                    ) : (
                        <>
                            <span>+</span>
                            Nouveau lien
                        </>
                    )}
                </button>
            </div>

            <AnimatePresence>
                {error && (
                    <motion.div
                        initial={{ opacity: 0, y: -10 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: -10 }}
                        className="bg-red-500/10 border border-red-500/20 rounded-lg p-3 text-red-400 text-sm flex items-center justify-between"
                    >
                        <span>{error}</span>
                        <button onClick={() => setError(null)} className="text-red-400/60 hover:text-red-400">✕</button>
                    </motion.div>
                )}
            </AnimatePresence>

            {links.length === 0 ? (
                <div className="text-center py-12 border border-dashed border-white/10 rounded-xl">
                    <p className="text-white/40 text-sm">Aucun lien d'invitation</p>
                    <p className="text-white/20 text-xs mt-1">Créez-en un pour inviter des membres</p>
                </div>
            ) : (
                <div className="space-y-3">
                    {links.map((link) => (
                        <motion.div
                            key={link.id}
                            initial={{ opacity: 0, y: 10 }}
                            animate={{ opacity: 1, y: 0 }}
                            className="bg-white/[0.02] border border-white/10 rounded-xl p-4 group hover:border-white/20 transition-colors"
                        >
                            <div className="flex items-center justify-between gap-4">
                                <div className="flex-1 min-w-0">
                                    <div className="flex items-center gap-3">
                                        <code className="text-lg font-mono text-cyan-400 tracking-wider">
                                            {link.code}
                                        </code>
                                        <button
                                            onClick={() => copyToClipboard(link.code, link.id)}
                                            className={`p-1.5 rounded transition-all ${
                                                copiedId === link.id
                                                    ? 'bg-green-500/20 text-green-400'
                                                    : 'bg-white/5 text-white/40 hover:bg-white/10 hover:text-white'
                                            }`}
                                            title="Copier le code"
                                        >
                                            {copiedId === link.id ? (
                                                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-4 h-4">
                                                    <path strokeLinecap="round" strokeLinejoin="round" d="M4.5 12.75l6 6 9-13.5" />
                                                </svg>
                                            ) : (
                                                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
                                                    <path strokeLinecap="round" strokeLinejoin="round" d="M15.666 3.888A2.25 2.25 0 0013.5 2.25h-3c-1.03 0-1.9.693-2.166 1.638m7.332 0c.055.194.084.4.084.612v0a.75.75 0 01-.75.75H9a.75.75 0 01-.75-.75v0c0-.212.03-.418.084-.612m7.332 0c.646.049 1.288.11 1.927.184 1.1.128 1.907 1.077 1.907 2.185V19.5a2.25 2.25 0 01-2.25 2.25H6.75A2.25 2.25 0 014.5 19.5V6.257c0-1.108.806-2.057 1.907-2.185a48.208 48.208 0 011.927-.184" />
                                                </svg>
                                            )}
                                        </button>
                                    </div>
                                </div>

                                <div className="flex items-center gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                                    <button
                                        onClick={() => handleRegenerateLink(link.id)}
                                        className="p-2 bg-white/5 text-white/40 hover:bg-white/10 hover:text-cyan-400 rounded-lg transition-colors"
                                        title="Régénérer le code"
                                    >
                                        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
                                            <path strokeLinecap="round" strokeLinejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0l3.181 3.183a8.25 8.25 0 0013.803-3.7M4.031 9.865a8.25 8.25 0 0113.803-3.7l3.181 3.182m0-4.991v4.99" />
                                        </svg>
                                    </button>
                                    <button
                                        onClick={() => handleDeleteLink(link.id)}
                                        className="p-2 bg-white/5 text-white/40 hover:bg-red-500/10 hover:text-red-400 rounded-lg transition-colors"
                                        title="Supprimer"
                                    >
                                        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4">
                                            <path strokeLinecap="round" strokeLinejoin="round" d="M14.74 9l-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 01-2.244 2.077H8.084a2.25 2.25 0 01-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 00-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 013.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 00-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 00-7.5 0" />
                                        </svg>
                                    </button>
                                </div>
                            </div>
                        </motion.div>
                    ))}
                </div>
            )}

            <div className="bg-cyan-500/5 border border-cyan-500/10 rounded-xl p-4 text-sm">
                <p className="text-cyan-400/80">
                    Partagez le code d'invitation avec vos amis. Ils pourront rejoindre le serveur en le saisissant dans "Rejoindre une Planète".
                </p>
            </div>
        </div>
    );
}