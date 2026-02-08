'use client';

export default function TypingIndicator({ users }) {
  if (!users || users.length === 0) return null;

  let text;
  if (users.length === 1) {
    text = `${users[0].username} est en train d'écrire`;
  } else if (users.length === 2) {
    text = `${users[0].username} et ${users[1].username} sont en train d'écrire`;
  } else {
    text = `${users[0].username} et ${users.length - 1} autres sont en train d'écrire`;
  }

  return (
    <div className="px-5 h-6 flex items-center shrink-0">
      <div className="flex items-center gap-2">
        <div className="flex gap-0.5">
          <span className="w-1.5 h-1.5 bg-cyan-400/60 rounded-full animate-bounce" style={{ animationDelay: '0ms' }} />
          <span className="w-1.5 h-1.5 bg-cyan-400/60 rounded-full animate-bounce" style={{ animationDelay: '150ms' }} />
          <span className="w-1.5 h-1.5 bg-cyan-400/60 rounded-full animate-bounce" style={{ animationDelay: '300ms' }} />
        </div>
        <span className="text-[11px] text-white/30 italic">{text}</span>
      </div>
    </div>
  );
}