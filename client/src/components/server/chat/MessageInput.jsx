'use client';

import { useState, useRef, useCallback, useEffect } from 'react';
import EmojiPicker, { Theme } from 'emoji-picker-react';

export default function MessageInput({ onSend, onStartTyping, onStopTyping, channelName }) {
  const [content, setContent] = useState('');
  const [showEmojiPicker, setShowEmojiPicker] = useState(false);
  const typingTimeoutRef = useRef(null);
  const isTypingRef = useRef(false);
  const inputRef = useRef(null);
  const pickerRef = useRef(null);
  useEffect(() => {
    inputRef.current?.focus();
    setContent('');
  }, [channelName]);

  useEffect(() => {
    function handleClickOutside(event) {
      if (pickerRef.current && !pickerRef.current.contains(event.target)) {
        setShowEmojiPicker(false);
      }
    }
    document.addEventListener("mousedown", handleClickOutside);
    return () => {
      document.removeEventListener("mousedown", handleClickOutside);
    };
  }, []);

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

  const onEmojiClick = (emojiData) => {
    setContent((prev) => prev + emojiData.emoji);
    handleTyping();
  };

  const handleSubmit = useCallback((e) => {
    e.preventDefault();
    if (!content.trim()) return;

    onSend(content);
    setContent('');
    setShowEmojiPicker(false);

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
    <div className="relative px-2 md:px-4 pb-2 md:pb-4 pt-1 shrink-0">
      
      {showEmojiPicker && (
        <div 
          ref={pickerRef}
          className="absolute bottom-20 right-8 z-50 shadow-2xl rounded-2xl overflow-hidden border border-white/10"
        >
          <EmojiPicker 
            theme={Theme.DARK}
            onEmojiClick={onEmojiClick}
            autoFocusSearch={false}
            width={350}
            height={400}
            lazyLoadEmojis={true}
            previewConfig={{ showPreview: false }}
          />
        </div>
      )}

      <form onSubmit={handleSubmit}>
        <div className="flex items-center bg-white/5 border border-white/10 rounded-xl overflow-visible focus-within:border-cyan-500/30 transition-colors">
          <input
            ref={inputRef}
            type="text"
            value={content}
            onChange={(e) => {
              setContent(e.target.value);
              handleTyping();
            }}
            onKeyDown={handleKeyDown}
            placeholder={`Envoyer un message dans #${channelName || '...'}`}
            className="flex-1 bg-transparent px-3 md:px-4 py-2.5 md:py-3 text-sm text-white placeholder-white/20 focus:outline-none min-w-0"
            autoComplete="off"
          />
          
          <button
            type="button"
            onClick={() => setShowEmojiPicker(!showEmojiPicker)}
            className={`p-2 mr-1 rounded-lg transition-colors ${showEmojiPicker ? 'text-yellow-400 bg-white/10' : 'text-white/30 hover:text-yellow-400 hover:bg-white/5'}`}
            title="Emojis"
          >
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6">
              <path strokeLinecap="round" strokeLinejoin="round" d="M15.182 15.182a4.5 4.5 0 01-6.364 0M21 12a9 9 0 11-18 0 9 9 0 0118 0zM9.75 9.75c0 .414-.168.75-.375.75S9 10.164 9 9.75 9.168 9 9.375 9s.375.336.375.75zm-.375 0h.008v.015h-.008V9.75zm5.625 0c0 .414-.168.75-.375.75s-.375-.336-.375-.75.168-.75.375-.75.375.336.375.75zm-.375 0h.008v.015h-.008V9.75z" />
            </svg>
          </button>

          <button
            type="submit"
            disabled={!content.trim()}
            className="px-4 py-3 text-white/30 hover:text-cyan-400 disabled:opacity-20 disabled:hover:text-white/30 transition-colors border-l border-white/5"
          >
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-5 h-5">
              <path strokeLinecap="round" strokeLinejoin="round" d="M6 12L3.269 3.126A59.768 59.768 0 0121.485 12 59.77 59.77 0 013.27 20.876L5.999 12zm0 0h7.5" />
            </svg>
          </button>
        </div>
      </form>
    </div>
  );
}