'use client';

import { useState } from 'react';
import Image from 'next/image';
import { getImageUrl } from '@/services/imageUtils';

function formatTime(dateStr) {
  const date = new Date(dateStr);
  const now = new Date();
  const diffMs = now - date;
  const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

  const time = date.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });

  if (diffDays === 0) return `Aujourd'hui à ${time}`;
  if (diffDays === 1) return `Hier à ${time}`;
  return `${date.toLocaleDateString('fr-FR')} à ${time}`;
}

export default function MessageItem({ message, currentUserId, userRole, onDelete, onEdit, author }) {
  const [isEditing, setIsEditing] = useState(false);
  const [editContent, setEditContent] = useState(message.content);
  const isOwn = message.user_id === currentUserId;
  const canDelete = isOwn || userRole >= 1;
  const isEdited = !!message.updated_at;

  const handleEditSubmit = (e) => {
    e.preventDefault();
    if (!editContent.trim()) return;
    onEdit(message.id, editContent.trim());
    setIsEditing(false);
  };

  const handleKeyDown = (e) => {
    if (e.key === 'Escape') {
      setIsEditing(false);
      setEditContent(message.content);
    }
  };

  return (
    <div className="group flex gap-3 px-5 py-1.5 hover:bg-white/[0.02] transition-colors">
      <div className="w-10 h-10 rounded-full overflow-hidden bg-white/10 shrink-0 mt-0.5">
        <Image
          src={getImageUrl(author?.avatar_url)}
          alt={message.username}
          width={40}
          height={40}
          className="w-full h-full object-cover"
          unoptimized
        />
      </div>

      <div className="flex-1 min-w-0">
        <div className="flex items-baseline gap-2">
          <span className="font-semibold text-sm text-white/90">{message.username}</span>
          <span className="text-[10px] text-white/40">{formatTime(message.created_at)}</span>
          {isEdited && <span className="text-[10px] text-white/20 italic">(modifié)</span>}
        </div>

        {isEditing ? (
          <form onSubmit={handleEditSubmit} className="mt-1">
            <input
              type="text"
              value={editContent}
              onChange={(e) => setEditContent(e.target.value)}
              onKeyDown={handleKeyDown}
              className="w-full bg-white/5 border border-white/10 rounded px-3 py-1.5 text-sm text-white focus:outline-none focus:border-cyan-500/50"
              autoFocus
            />
            <div className="flex gap-2 mt-1 text-[10px] text-white/30">
              <span>Entrée pour sauvegarder</span>
              <span>·</span>
              <span>Échap pour annuler</span>
            </div>
          </form>
        ) : (
          <p className="text-sm text-white/70 break-words whitespace-pre-wrap">{message.content}</p>
        )}

        {message.attachment_urls?.length > 0 && (
          <div className="flex flex-wrap gap-2 mt-2">
            {message.attachment_urls.map((url, i) => (
              <a
                key={i}
                href={getImageUrl(url)}
                target="_blank"
                rel="noopener noreferrer"
                className="max-w-xs"
              >
                <Image
                  src={getImageUrl(url)}
                  alt="Pièce jointe"
                  width={300}
                  height={200}
                  className="rounded-lg border border-white/10 max-h-60 object-cover"
                  unoptimized
                />
              </a>
            ))}
          </div>
        )}
      </div>

      {!isEditing && (canDelete || isOwn) && (
        <div className="opacity-0 group-hover:opacity-100 transition-opacity flex items-start gap-1 shrink-0 pt-1">
          {isOwn && (
            <button
              onClick={() => { setIsEditing(true); setEditContent(message.content); }}
              className="p-1 rounded hover:bg-white/10 text-white/30 hover:text-white/60 transition-all"
              title="Modifier"
            >
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-3.5 h-3.5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M16.862 4.487l1.687-1.688a1.875 1.875 0 112.652 2.652L10.582 16.07a4.5 4.5 0 01-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 011.13-1.897l8.932-8.931z" />
              </svg>
            </button>
          )}

          {canDelete && (
            <button
              onClick={() => onDelete(message.id)}
              className="p-1 rounded hover:bg-red-500/20 text-white/30 hover:text-red-400 transition-all"
              title="Supprimer"
            >
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-3.5 h-3.5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M14.74 9l-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 01-2.244 2.077H8.084a2.25 2.25 0 01-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 00-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 013.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 00-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 00-7.5 0" />
              </svg>
            </button>
          )}
        </div>
      )}
    </div>
  );
}