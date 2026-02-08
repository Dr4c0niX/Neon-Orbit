'use client';

import { useState, useRef, useCallback, useEffect } from 'react';

export default function MessageInput({ onSend, onStartTyping, onStopTyping, channelName }) {
  const [content, setContent] = useState('');
  const typingTimeoutRef = useRef(null);
  const isTypingRef = useRef(false);
  const inputRef = useRef(null);

  useEffect(() => {
    inputRef.current?.focus();
    setContent('');
  }, [channelName]);

  const handleTyping = useCallback(() => {
    if (!isTypingRef.current) {
      isTypingRef.current = true;
      onStartTyping();
    }

    if (typingTimeoutRef.current) {
      clearTimeout(typingTimeoutRef.current);
    }

    // enlever le is typing au bout de 3s d'inactivité
    typingTimeoutRef.current = setTimeout(() => {
      isTypingRef.current = false;
      onStopTyping();
    }, 3000);
  }, [onStartTyping, onStopTyping]);

  const handleSubmit = useCallback((e) => {
    e.preventDefault();
    if (!content.trim()) return;

    onSend(content);
    setContent('');

    if (typingTimeoutRef.current) {
      clearTimeout(typingTimeoutRef.current);
    }
    if (isTypingRef.current) {
      isTypingRef.current = false;
      onStopTyping();
    }
  }, [content, onSend, onStopTyping]);

  const handleKeyDown = useCallback((e) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSubmit(e);
    }
  }, [handleSubmit]);

  useEffect(() => {
    return () => {
      if (typingTimeoutRef.current) {
        clearTimeout(typingTimeoutRef.current);
      }
    };
  }, []);

  return (
    <form onSubmit={handleSubmit} className="px-4 pb-4 pt-1 shrink-0">
      <div className="flex items-center bg-white/5 border border-white/10 rounded-xl overflow-hidden focus-within:border-cyan-500/30 transition-colors">
        <input
          ref={inputRef}
          type="text"
          value={content}
          onChange={(e) => {
            setContent(e.target.value);
            if (e.target.value) handleTyping();
          }}
          onKeyDown={handleKeyDown}
          placeholder={`Envoyer un message dans #${channelName || '...'}`}
          className="flex-1 bg-transparent px-4 py-3 text-sm text-white placeholder-white/20 focus:outline-none"
          autoComplete="off"
        />
        <button
          type="submit"
          disabled={!content.trim()}
          className="px-4 py-3 text-white/30 hover:text-cyan-400 disabled:opacity-20 disabled:hover:text-white/30 transition-colors"
        >
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-5 h-5">
            <path strokeLinecap="round" strokeLinejoin="round" d="M6 12L3.269 3.126A59.768 59.768 0 0121.485 12 59.77 59.77 0 013.27 20.876L5.999 12zm0 0h7.5" />
          </svg>
        </button>
      </div>
    </form>
  );
}