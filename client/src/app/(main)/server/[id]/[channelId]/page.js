'use client';

import { useState, useEffect, useRef, useCallback } from 'react';
import { useParams } from 'next/navigation';
import { useWebSocket } from '@/context/WebSocketContext';
import { useAuth } from '@/context/AuthContext';
import { useServer } from '../layout';
import MessageList from '@/components/server/chat/MessageList';
import MessageInput from '@/components/server/chat/MessageInput';
import TypingIndicator from '@/components/server/chat/TypingIndicator';
import { channelsApi } from '@/services/api';

export default function ChannelPage() {
  const { id: serverId, channelId } = useParams();
  const { user } = useAuth();
  const { sendMessage, addListener } = useWebSocket();
  const { channels, userRole, members, setLeftSidebarOpen, setRightSidebarOpen } = useServer();

  const [messages, setMessages] = useState([]);
  const [loading, setLoading] = useState(true);
  const [loadingMore, setLoadingMore] = useState(false);
  const [hasMore, setHasMore] = useState(true);
  const [typingUsers, setTypingUsers] = useState([]);

  const typingTimeoutsRef = useRef({});

  const channel = channels?.find(c => c.id === channelId);

  const fetchMessages = useCallback(async (before = null) => {
    if (!channelId) return [];
    try {
      const msgs = await channelsApi.getMessages(channelId, { limit: 50, before });
      return msgs || [];
    } catch (error) {
      console.error('Erreur chargement messages:', error);
      return [];
    }
  }, [channelId]);

  useEffect(() => {
    if (!channelId) return;

    setMessages([]);
    setHasMore(true);
    setLoading(true);
    setTypingUsers([]);

    Object.values(typingTimeoutsRef.current).forEach(clearTimeout);
    typingTimeoutsRef.current = {};

    sendMessage({ type: 'join_channel', channel_id: channelId });

    fetchMessages().then(msgs => {
      if (msgs && msgs.length > 0) {
        setMessages(msgs.reverse());
        setHasMore(msgs.length >= 50);
      } else {
        setMessages([]);
        setHasMore(false);
      }
      setLoading(false);
    });

    return () => {
      sendMessage({ type: 'leave_channel', channel_id: channelId });
    };
  }, [channelId, sendMessage, fetchMessages]);

  const loadMore = useCallback(async () => {
    if (loadingMore || !hasMore || messages.length === 0) return;
    setLoadingMore(true);

    const oldestMessage = messages[0];
    const before = oldestMessage?.created_at;

    const olderMsgs = await fetchMessages(before);
    if (olderMsgs && olderMsgs.length > 0) {
      setMessages(prev => [...olderMsgs.reverse(), ...prev]);
      setHasMore(olderMsgs.length >= 50);
    } else {
      setHasMore(false);
    }
    setLoadingMore(false);
  }, [loadingMore, hasMore, messages, fetchMessages]);

  useEffect(() => {
    const removeListener = addListener((msg) => {
      switch (msg.type) {
        case 'new_message':
          if (msg.message?.channel_id === channelId) {
            setMessages(prev => [...prev, msg.message]);
          }
          break;

        case 'message_updated':
          if (msg.message?.channel_id === channelId) {
            setMessages(prev =>
              prev.map(m => m.id === msg.message.id ? msg.message : m)
            );
          }
          break;

        case 'message_deleted':
          if (msg.channel_id === channelId) {
            setMessages(prev => prev.filter(m => m.id !== msg.message_id));
          }
          break;

        case 'user_typing':
          if (msg.channel_id === channelId && msg.user_id !== user?.id) {
            setTypingUsers(prev => {
              if (prev.find(u => u.user_id === msg.user_id)) return prev;
              return [...prev, { user_id: msg.user_id, username: msg.username }];
            });

            if (typingTimeoutsRef.current[msg.user_id]) {
              clearTimeout(typingTimeoutsRef.current[msg.user_id]);
            }

            typingTimeoutsRef.current[msg.user_id] = setTimeout(() => {
              setTypingUsers(prev => prev.filter(u => u.user_id !== msg.user_id));
              delete typingTimeoutsRef.current[msg.user_id];
            }, 4000);
          }
          break;

        case 'user_stopped_typing':
          if (msg.channel_id === channelId) {
            if (typingTimeoutsRef.current[msg.user_id]) {
              clearTimeout(typingTimeoutsRef.current[msg.user_id]);
              delete typingTimeoutsRef.current[msg.user_id];
            }
            setTypingUsers(prev => prev.filter(u => u.user_id !== msg.user_id));
          }
          break;

        default:
          break;
      }
    });

    return () => {
      removeListener();
      Object.values(typingTimeoutsRef.current).forEach(clearTimeout);
      typingTimeoutsRef.current = {};
    };
  }, [addListener, channelId, user?.id]);

  const handleSendMessage = useCallback((content, attachmentUrls = []) => {
    if (!content.trim() && attachmentUrls.length === 0) return;

    sendMessage({
      type: 'send_message',
      channel_id: channelId,
      content: content.trim(),
      attachment_urls: attachmentUrls.length > 0 ? attachmentUrls : undefined,
    });
  }, [channelId, sendMessage]);

  const handleStartTyping = useCallback(() => {
    sendMessage({ type: 'start_typing', channel_id: channelId });
  }, [channelId, sendMessage]);

  const handleStopTyping = useCallback(() => {
    sendMessage({ type: 'stop_typing', channel_id: channelId });
  }, [channelId, sendMessage]);

  return (
    <div className="flex-1 flex flex-col h-full overflow-hidden bg-[#0a0a0f]">
      <div className="h-12 px-4 md:px-5 flex items-center border-b border-white/10 bg-black/20 shrink-0 justify-between">
        <div className="flex items-center min-w-0">
          {/* menu mobile */}
          <button 
            onClick={() => setLeftSidebarOpen(true)}
            className="p-2 mr-2 md:hidden text-white/40 hover:text-white"
          >
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6">
              <path strokeLinecap="round" strokeLinejoin="round" d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5" />
            </svg>
          </button>

          <span className="text-white/30 mr-2 text-xl">#</span>
          <h2 className="text-white font-semibold text-sm truncate">
            {channel?.name || 'Chargement...'}
          </h2>
        </div>

        {/* liste users mobile */}
        <button 
          onClick={() => setRightSidebarOpen(true)}
          className="p-2 md:hidden text-white/40 hover:text-white"
        >
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6">
            <path strokeLinecap="round" strokeLinejoin="round" d="M15.75 6a3.75 3.75 0 11-7.5 0 3.75 3.75 0 017.5 0zM4.501 20.118a7.5 7.5 0 0114.998 0A17.933 17.933 0 0112 21.75c-2.676 0-5.216-.584-7.499-1.632z" />
          </svg>
        </button>
      </div>

      <MessageList
        messages={messages}
        loading={loading}
        loadingMore={loadingMore}
        hasMore={hasMore}
        onLoadMore={loadMore}
        currentUserId={user?.id}
        userRole={userRole}
        serverId={serverId}
        channelId={channelId}
        members={members}
      />

      <TypingIndicator users={typingUsers} />

      <MessageInput
        onSend={handleSendMessage}
        onStartTyping={handleStartTyping}
        onStopTyping={handleStopTyping}
        channelName={channel?.name}
      />
    </div>
  );
}