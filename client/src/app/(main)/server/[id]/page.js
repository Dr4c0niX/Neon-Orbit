'use client';

import { useEffect } from 'react';
import { useParams, useRouter } from 'next/navigation';
import { useServer } from './layout';

export default function ServerPage() {
  const { id } = useParams();
  const router = useRouter();
  const { channels, loading } = useServer();

  useEffect(() => {
    if (!loading && channels && channels.length > 0) {
      // redirection vers premier channel
      router.replace(`/server/${id}/${channels[0].id}`);
    }
  }, [channels, loading, id, router]);

  // aucun channel
  if (!loading && channels && channels.length === 0) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center gap-4 text-white/30">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1} stroke="currentColor" className="w-16 h-16 opacity-30">
          <path strokeLinecap="round" strokeLinejoin="round" d="M8.625 12a.375.375 0 11-.75 0 .375.375 0 01.75 0zm0 0H8.25m4.125 0a.375.375 0 11-.75 0 .375.375 0 01.75 0zm0 0H12m4.125 0a.375.375 0 11-.75 0 .375.375 0 01.75 0zm0 0h-.375M21 12c0 4.556-4.03 8.25-9 8.25a9.764 9.764 0 01-2.555-.337A5.972 5.972 0 015.41 20.97a5.969 5.969 0 01-.474-.065 4.48 4.48 0 00.978-2.025c.09-.457-.133-.901-.467-1.226C3.93 16.178 3 14.189 3 12c0-4.556 4.03-8.25 9-8.25s9 3.694 9 8.25z" />
        </svg>
        <div className="text-center">
          <h2 className="text-lg font-semibold mb-1">Aucun salon pour le moment</h2>
        </div>
      </div>
    );
  }

  return (
    <div className="flex-1 flex items-center justify-center">
      <div className="w-8 h-8 border-2 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin" />
    </div>
  );
}
