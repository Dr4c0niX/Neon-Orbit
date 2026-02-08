import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { membersApi, serversApi } from '@/services/api';

export default function LeaveServerManagement({ serverId, serverName, isOwner, onClose }) {
    const router = useRouter();
    const [isLeaving, setIsLeaving] = useState(false);
    const [isDeleting, setIsDeleting] = useState(false);
    const [confirmDelete, setConfirmDelete] = useState(false);
    const [deleteConfirmText, setDeleteConfirmText] = useState('');

    const handleLeaveServer = async () => {
        if (!confirm('Êtes-vous sûr de vouloir quitter ce serveur?\n\nVous devrez être réinvité pour y accéder à nouveau.')) return;

        setIsLeaving(true);
        try {
            await membersApi.leave(serverId);
            router.push('/home');
        } catch (error) {
            console.error('Erreur lors de la sortie:', error);
            alert(error.response?.data?.error || 'Erreur lors de la sortie du serveur');
        } finally {
            setIsLeaving(false);
        }
    };

    const handleDeleteServer = async () => {
        if (deleteConfirmText !== serverName) {
            alert('Le nom du serveur ne correspond pas.');
            return;
        }

        setIsDeleting(true);
        try {
            await serversApi.delete(serverId);
            router.push('/home');
        } catch (error) {
            console.error('Erreur suppression:', error);
            alert(error.response?.data?.error || 'Erreur lors de la suppression');
        } finally {
            setIsDeleting(false);
        }
    };

    return (
        <div className="space-y-6">
            {!isOwner && (
                <div className="bg-orange-500/5 border border-orange-500/20 rounded-xl p-5">
                    <div className="flex items-start gap-4">
                        <div className="p-2 bg-orange-500/10 rounded-lg">
                            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-orange-400">
                                <path strokeLinecap="round" strokeLinejoin="round" d="M15.75 9V5.25A2.25 2.25 0 0013.5 3h-6a2.25 2.25 0 00-2.25 2.25v13.5A2.25 2.25 0 007.5 21h6a2.25 2.25 0 002.25-2.25V15m3 0l3-3m0 0l-3-3m3 3H9" />
                            </svg>
                        </div>
                        <div className="flex-1">
                            <h3 className="text-orange-400 font-bold mb-1">Quitter le serveur</h3>
                            <p className="text-white/50 text-sm mb-4">
                                Vous ne pourrez plus accéder à ce serveur et devrez être réinvité pour y revenir.
                            </p>
                            <button
                                onClick={handleLeaveServer}
                                disabled={isLeaving}
                                className="px-4 py-2 bg-orange-500/20 text-orange-400 rounded-lg hover:bg-orange-500/30 transition-colors disabled:opacity-50 text-sm font-medium"
                            >
                                {isLeaving ? (
                                    <span className="flex items-center gap-2">
                                        <svg className="animate-spin h-4 w-4" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                                            <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                                            <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                                        </svg>
                                        Départ en cours...
                                    </span>
                                ) : 'Quitter le serveur'}
                            </button>
                        </div>
                    </div>
                </div>
            )}

            {isOwner && (
                <>
                    <div className="bg-red-500/5 border border-red-500/20 rounded-xl p-5">
                        <div className="flex items-start gap-4">
                            <div className="p-2 bg-red-500/10 rounded-lg">
                                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-red-400">
                                    <path strokeLinecap="round" strokeLinejoin="round" d="M14.74 9l-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 01-2.244 2.077H8.084a2.25 2.25 0 01-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 00-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 013.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 00-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 00-7.5 0" />
                                </svg>
                            </div>
                            <div className="flex-1">
                                <h3 className="text-red-400 font-bold mb-1">Supprimer le serveur</h3>
                                <p className="text-white/50 text-sm mb-2">
                                    Cette action est <strong className="text-red-400">irréversible</strong>. Tous les canaux, messages et membres seront supprimés définitivement.
                                </p>
                                
                                {!confirmDelete ? (
                                    <button
                                        onClick={() => setConfirmDelete(true)}
                                        className="px-4 py-2 bg-red-500/20 text-red-400 rounded-lg hover:bg-red-500/30 transition-colors text-sm font-medium"
                                    >
                                        Supprimer le serveur
                                    </button>
                                ) : (
                                    <div className="space-y-3 mt-4 p-4 bg-red-500/5 border border-red-500/10 rounded-lg">
                                        <p className="text-sm text-white/60">
                                            Tapez <strong className="text-red-400 font-mono">{serverName}</strong> pour confirmer:
                                        </p>
                                        <input
                                            type="text"
                                            value={deleteConfirmText}
                                            onChange={(e) => setDeleteConfirmText(e.target.value)}
                                            className="w-full bg-black/50 border border-red-500/20 rounded-lg px-3 py-2 text-white text-sm focus:outline-none focus:border-red-500/50"
                                            placeholder={serverName}
                                        />
                                        <div className="flex gap-2">
                                            <button
                                                onClick={() => {
                                                    setConfirmDelete(false);
                                                    setDeleteConfirmText('');
                                                }}
                                                className="px-3 py-1.5 bg-white/10 text-white/60 rounded-lg hover:bg-white/20 transition-colors text-sm"
                                            >
                                                Annuler
                                            </button>
                                            <button
                                                onClick={handleDeleteServer}
                                                disabled={isDeleting || deleteConfirmText !== serverName}
                                                className="px-3 py-1.5 bg-red-500/20 text-red-400 rounded-lg hover:bg-red-500/30 transition-colors disabled:opacity-50 text-sm font-medium"
                                            >
                                                {isDeleting ? 'Suppression...' : 'Confirmer la suppression'}
                                            </button>
                                        </div>
                                    </div>
                                )}
                            </div>
                        </div>
                    </div>
                    <div className="bg-cyan-500/5 border border-cyan-500/20 rounded-xl p-4 text-sm">
                        <p className="text-cyan-400/80">Pour quitter le serveur sans le supprimer, transférez d'abord la propriété à un autre membre dans l'onglet "Membres".</p>
                    </div>
                </>
            )}
        </div>
    );
}