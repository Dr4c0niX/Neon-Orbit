'use client';

import { useEffect, useRef, useCallback } from 'react';
import { useWebSocket } from '@/context/WebSocketContext';
import MessageItem from './MessageItem';

export default function MessageList({ messages, loading, loadingMore, hasMore, onLoadMore, currentUserId, userRole, serverId, channelId, members }) {
  const bottomRef = useRef(null);
  const containerRef = useRef(null);
  const shouldAutoScroll = useRef(true);
  const prevMessagesLength = useRef(0);
  const { sendMessage } = useWebSocket();

  useEffect(() => {
    if (shouldAutoScroll.current && messages.length > prevMessagesLength.current) {
      bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
    }
    prevMessagesLength.current = messages.length;
  }, [messages]);

  useEffect(() => {
    if (!loading && messages.length > 0) {
      bottomRef.current?.scrollIntoView();
    }
  }, [loading, channelId]);

  const handleScroll = useCallback(() => {
    const container = containerRef.current;
    if (!container) return;

    const { scrollTop, scrollHeight, clientHeight } = container;
    shouldAutoScroll.current = scrollHeight - scrollTop - clientHeight < 100;

    if (scrollTop < 50 && hasMore && !loadingMore) {
      onLoadMore();
    }
  }, [hasMore, loadingMore, onLoadMore]);

  const handleDelete = useCallback((messageId) => {
    sendMessage({ type: 'delete_message', message_id: messageId });
  }, [sendMessage]);

  const handleEdit = useCallback((messageId, content) => {
    sendMessage({ type: 'edit_message', message_id: messageId, content });
  }, [sendMessage]);

  if (loading) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <div className="w-8 h-8 border-2 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin" />
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      onScroll={handleScroll}
      className="flex-1 overflow-y-auto"
    >
      {loadingMore && (
        <div className="flex justify-center py-4">
          <div className="w-5 h-5 border-2 border-cyan-500/20 border-t-cyan-500 rounded-full animate-spin" />
        </div>
      )}

      {messages.length === 0 && (
        <div className="flex-1 flex flex-col items-center justify-center h-full text-white/50 gap-2">
          <span className="text-4xl">💬</span>
          <p className="text-sm">Aucun message pour le moment</p>
          <p className="text-xs text-white/30">Soyez le premier à parler !</p>
        </div>
      )}

      <div className="py-4">
        {messages.map((msg) => (
          <MessageItem
            key={msg.id}
            message={msg}
            currentUserId={currentUserId}
            userRole={userRole}
            onDelete={handleDelete}
            onEdit={handleEdit}
            author={members?.find(m => m.user_id === msg.user_id)}
          />
        ))}
      </div>

      <div ref={bottomRef} />
    </div>
  );
}