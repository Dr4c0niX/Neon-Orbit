import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import MessageList from './MessageList';

beforeEach(() => {
  Element.prototype.scrollIntoView = vi.fn();
});

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/context/WebSocketContext', () => ({
  useWebSocket: () => ({
    sendMessage: vi.fn(),
  })
}));

const baseMessages = [
  {
    id: 'msg-1',
    content: 'Hello',
    username: 'User1',
    user_id: 'u1',
    created_at: new Date().toISOString(),
    updated_at: null,
    attachment_urls: [],
  },
  {
    id: 'msg-2',
    content: 'World',
    username: 'User2',
    user_id: 'u2',
    created_at: new Date().toISOString(),
    updated_at: null,
    attachment_urls: [],
  },
];

const members = [
  { user_id: 'u1', username: 'User1', avatar_url: '/test.png' },
  { user_id: 'u2', username: 'User2', avatar_url: '/test2.png' },
];

describe('MessageList', () => {
  it('shows loading spinner when loading', () => {
    const { container } = render(
      <MessageList messages={[]} loading={true} loadingMore={false} hasMore={false} onLoadMore={() => {}} currentUserId="u1" userRole={0} serverId="s1" channelId="c1" members={members} />
    );
    expect(container.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('shows empty state when no messages', () => {
    render(
      <MessageList messages={[]} loading={false} loadingMore={false} hasMore={false} onLoadMore={() => {}} currentUserId="u1" userRole={0} serverId="s1" channelId="c1" members={members} />
    );
    expect(screen.getByText('Aucun message pour le moment')).toBeInTheDocument();
  });

  it('renders messages', () => {
    render(
      <MessageList messages={baseMessages} loading={false} loadingMore={false} hasMore={false} onLoadMore={() => {}} currentUserId="u1" userRole={0} serverId="s1" channelId="c1" members={members} />
    );
    expect(screen.getByText('Hello')).toBeInTheDocument();
    expect(screen.getByText('World')).toBeInTheDocument();
  });

  it('shows loading more spinner', () => {
    const { container } = render(
      <MessageList messages={baseMessages} loading={false} loadingMore={true} hasMore={true} onLoadMore={() => {}} currentUserId="u1" userRole={0} serverId="s1" channelId="c1" members={members} />
    );
    const spinners = container.querySelectorAll('.animate-spin');
    expect(spinners.length).toBeGreaterThan(0);
  });

  it('shows encouragement for empty state', () => {
    render(
      <MessageList messages={[]} loading={false} loadingMore={false} hasMore={false} onLoadMore={() => {}} currentUserId="u1" userRole={0} serverId="s1" channelId="c1" members={members} />
    );
    expect(screen.getByText('Soyez le premier à parler !')).toBeInTheDocument();
  });
});
