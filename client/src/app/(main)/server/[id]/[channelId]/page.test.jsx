import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, act, waitFor } from '@testing-library/react';

const mockSendMessage = vi.fn();
const mockAddListener = vi.fn(() => vi.fn());

vi.mock('next/navigation', () => ({
  useParams: () => ({ id: 's1', channelId: 'c1' }),
}));

vi.mock('@/context/WebSocketContext', () => ({
  useWebSocket: () => ({
    sendMessage: mockSendMessage,
    addListener: mockAddListener,
  }),
}));

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({ user: { id: 'u1', username: 'TestUser' } }),
}));

vi.mock('../layout', () => ({
  useServer: () => ({
    channels: [{ id: 'c1', name: 'general' }],
    userRole: 2,
    members: [{ user_id: 'u1', username: 'TestUser' }],
    setLeftSidebarOpen: vi.fn(),
    setRightSidebarOpen: vi.fn(),
  }),
}));

const mockGetMessages = vi.fn();

vi.mock('@/services/api', () => ({
  channelsApi: {
    getMessages: (...args) => mockGetMessages(...args),
  },
}));

vi.mock('@/components/server/chat/MessageList', () => ({
  default: ({ messages, loading, loadingMore, hasMore, onLoadMore }) => (
    <div data-testid="message-list">
      {loading && <span data-testid="loading">Loading</span>}
      {loadingMore && <span data-testid="loading-more">Loading more</span>}
      <span data-testid="message-count">{messages.length}</span>
      <span data-testid="has-more">{String(hasMore)}</span>
      <button data-testid="load-more" onClick={onLoadMore}>Load more</button>
    </div>
  ),
}));

vi.mock('@/components/server/chat/MessageInput', () => ({
  default: ({ onSend, onStartTyping, onStopTyping, channelName }) => (
    <div data-testid="message-input">
      <span data-testid="channel-name">{channelName}</span>
      <button data-testid="send-btn" onClick={() => onSend('hello', [])}>Send</button>
      <button data-testid="send-empty" onClick={() => onSend('  ', [])}>Send Empty</button>
      <button data-testid="start-typing" onClick={onStartTyping}>Start Typing</button>
      <button data-testid="stop-typing" onClick={onStopTyping}>Stop Typing</button>
    </div>
  ),
}));

vi.mock('@/components/server/chat/TypingIndicator', () => ({
  default: ({ users }) => <div data-testid="typing-indicator">{users?.length || 0}</div>,
}));

import ChannelPage from './page';

describe('ChannelPage', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockGetMessages.mockResolvedValue([]);
    Element.prototype.scrollIntoView = vi.fn();
  });

  it('renders channel name in header', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(screen.getAllByText('general').length).toBeGreaterThan(0);
  });

  it('renders message list component', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    await waitFor(() => {
      expect(screen.getByTestId('message-list')).toBeInTheDocument();
    });
  });

  it('renders message input component', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(screen.getByTestId('message-input')).toBeInTheDocument();
  });

  it('renders typing indicator', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(screen.getByTestId('typing-indicator')).toBeInTheDocument();
  });

  it('sends join_channel message on mount', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(mockSendMessage).toHaveBeenCalledWith({ type: 'join_channel', channel_id: 'c1' });
  });

  it('fetches messages on mount', async () => {
    mockGetMessages.mockResolvedValue([
      { id: 'm1', content: 'hello', channel_id: 'c1', created_at: '2024-01-01' },
    ]);

    await act(async () => {
      render(<ChannelPage />);
    });

    await waitFor(() => {
      expect(mockGetMessages).toHaveBeenCalledWith('c1', { limit: 50, before: null });
    });
  });

  it('shows channel hashtag symbol', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(screen.getByText('#')).toBeInTheDocument();
  });

  it('passes channel name to message input', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(screen.getByTestId('channel-name').textContent).toBe('general');
  });

  it('sends message via send button', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });

    act(() => {
      screen.getByTestId('send-btn').click();
    });

    expect(mockSendMessage).toHaveBeenCalledWith({
      type: 'send_message',
      channel_id: 'c1',
      content: 'hello',
      attachment_urls: undefined,
    });
  });

  it('does not send empty messages', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });

    mockSendMessage.mockClear();
    act(() => {
      screen.getByTestId('send-empty').click();
    });

    // sendMessage for send_message type should not have been called
    const sendCalls = mockSendMessage.mock.calls.filter(c => c[0].type === 'send_message');
    expect(sendCalls.length).toBe(0);
  });

  it('sends start_typing message', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });

    act(() => {
      screen.getByTestId('start-typing').click();
    });

    expect(mockSendMessage).toHaveBeenCalledWith({ type: 'start_typing', channel_id: 'c1' });
  });

  it('sends stop_typing message', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });

    act(() => {
      screen.getByTestId('stop-typing').click();
    });

    expect(mockSendMessage).toHaveBeenCalledWith({ type: 'stop_typing', channel_id: 'c1' });
  });

  it('adds websocket listener on mount', async () => {
    await act(async () => {
      render(<ChannelPage />);
    });
    expect(mockAddListener).toHaveBeenCalled();
  });

  it('handles new_message from listener', async () => {
    let listenerCallback;
    mockAddListener.mockImplementation((cb) => {
      listenerCallback = cb;
      return vi.fn();
    });

    await act(async () => {
      render(<ChannelPage />);
    });

    await waitFor(() => {
      expect(listenerCallback).toBeDefined();
    });

    act(() => {
      listenerCallback({ type: 'new_message', message: { id: 'm2', channel_id: 'c1', content: 'new msg' } });
    });

    await waitFor(() => {
      expect(screen.getByTestId('message-count').textContent).toBe('1');
    });
  });

  it('handles message_updated from listener', async () => {
    let listenerCallback;
    mockAddListener.mockImplementation((cb) => {
      listenerCallback = cb;
      return vi.fn();
    });
    mockGetMessages.mockResolvedValue([
      { id: 'm1', content: 'original', channel_id: 'c1', created_at: '2024-01-01' },
    ]);

    await act(async () => {
      render(<ChannelPage />);
    });

    await waitFor(() => {
      expect(screen.getByTestId('message-count').textContent).toBe('1');
    });

    act(() => {
      listenerCallback({ type: 'message_updated', message: { id: 'm1', channel_id: 'c1', content: 'updated' } });
    });

    expect(screen.getByTestId('message-count').textContent).toBe('1');
  });

  it('handles message_deleted from listener', async () => {
    let listenerCallback;
    mockAddListener.mockImplementation((cb) => {
      listenerCallback = cb;
      return vi.fn();
    });
    mockGetMessages.mockResolvedValue([
      { id: 'm1', content: 'hello', channel_id: 'c1', created_at: '2024-01-01' },
    ]);

    await act(async () => {
      render(<ChannelPage />);
    });

    await waitFor(() => {
      expect(screen.getByTestId('message-count').textContent).toBe('1');
    });

    act(() => {
      listenerCallback({ type: 'message_deleted', channel_id: 'c1', message_id: 'm1' });
    });

    await waitFor(() => {
      expect(screen.getByTestId('message-count').textContent).toBe('0');
    });
  });

  it('handles user_typing from listener', async () => {
    vi.useFakeTimers();
    let listenerCallback;
    mockAddListener.mockImplementation((cb) => {
      listenerCallback = cb;
      return vi.fn();
    });

    await act(async () => {
      render(<ChannelPage />);
    });

    act(() => {
      listenerCallback({ type: 'user_typing', channel_id: 'c1', user_id: 'u2', username: 'OtherUser' });
    });

    expect(screen.getByTestId('typing-indicator').textContent).toBe('1');
    vi.useRealTimers();
  });

  it('handles user_stopped_typing from listener', async () => {
    let listenerCallback;
    mockAddListener.mockImplementation((cb) => {
      listenerCallback = cb;
      return vi.fn();
    });

    await act(async () => {
      render(<ChannelPage />);
    });

    act(() => {
      listenerCallback({ type: 'user_typing', channel_id: 'c1', user_id: 'u2', username: 'OtherUser' });
    });

    act(() => {
      listenerCallback({ type: 'user_stopped_typing', channel_id: 'c1', user_id: 'u2' });
    });

    expect(screen.getByTestId('typing-indicator').textContent).toBe('0');
  });

  it('sets hasMore false when fewer than 50 messages', async () => {
    mockGetMessages.mockResolvedValue([
      { id: 'm1', content: 'hello', channel_id: 'c1', created_at: '2024-01-01' },
    ]);

    await act(async () => {
      render(<ChannelPage />);
    });

    await waitFor(() => {
      expect(screen.getByTestId('has-more').textContent).toBe('false');
    });
  });

  it('ignores new_message for other channel', async () => {
    let listenerCallback;
    mockAddListener.mockImplementation((cb) => {
      listenerCallback = cb;
      return vi.fn();
    });

    await act(async () => {
      render(<ChannelPage />);
    });

    act(() => {
      listenerCallback({ type: 'new_message', message: { id: 'm2', channel_id: 'c999', content: 'other' } });
    });

    expect(screen.getByTestId('message-count').textContent).toBe('0');
  });
});
