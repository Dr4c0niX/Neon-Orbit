import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, act } from '@testing-library/react';
import { WebSocketProvider, useWebSocket } from './WebSocketContext';

let mockWsInstance;
let MockWebSocket;

beforeEach(() => {
  mockWsInstance = {
    send: vi.fn(),
    close: vi.fn(),
    readyState: 1,
    onopen: null,
    onmessage: null,
    onclose: null,
    onerror: null,
  };

  MockWebSocket = vi.fn(function() {
    this.send = vi.fn();
    this.close = vi.fn();
    this.readyState = 1;
    this.onopen = null;
    this.onmessage = null;
    this.onclose = null;
    this.onerror = null;
    // Store reference so tests can access callbacks
    mockWsInstance = this;
  });
  MockWebSocket.OPEN = 1;
  global.WebSocket = MockWebSocket;

  vi.stubEnv('NEXT_PUBLIC_WS_URL', 'ws://localhost:8080/ws');

  // Mock localStorage
  Object.defineProperty(window, 'localStorage', {
    value: {
      getItem: vi.fn((key) => key === 'token' ? 'test-token' : null),
      setItem: vi.fn(),
      removeItem: vi.fn(),
    },
    writable: true,
  });
});

afterEach(() => {
  vi.restoreAllMocks();
});

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({
    user: { id: 'u1', username: 'TestUser' },
  }),
}));

function TestConsumer() {
  const ws = useWebSocket();
  if (!ws) return <div>no context</div>;
  return (
    <div>
      <span data-testid="connected">{String(ws.isConnected)}</span>
      <span data-testid="authenticated">{String(ws.isAuthenticated)}</span>
      <button onClick={() => ws.sendMessage({ type: 'test' })}>send</button>
      <button onClick={() => ws.reconnect()}>reconnect</button>
      <span data-testid="online">{String(ws.isUserOnline('s1', 'u1'))}</span>
      <span data-testid="online-users">{JSON.stringify(ws.getOnlineUsersForServer('s1'))}</span>
    </div>
  );
}

describe('WebSocketContext', () => {
  it('provides context to children', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    expect(screen.getByTestId('connected')).toBeInTheDocument();
  });

  it('connects to websocket on mount', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    expect(MockWebSocket).toHaveBeenCalled();
  });

  it('sends authenticate on open', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
    });
    expect(mockWsInstance.send).toHaveBeenCalledWith(JSON.stringify({ type: 'authenticate', token: 'test-token' }));
  });

  it('sets isConnected to true on open', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
    });
    expect(screen.getByTestId('connected').textContent).toBe('true');
  });

  it('handles authenticated message', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'authenticated' }) });
    });
    expect(screen.getByTestId('authenticated').textContent).toBe('true');
  });

  it('handles presence_list message', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'presence_list', server_id: 's1', users: [{ user_id: 'u1' }] }) });
    });
    expect(screen.getByTestId('online').textContent).toBe('true');
  });

  it('handles user_online message', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'user_online', server_id: 's1', user_id: 'u1' }) });
    });
    expect(screen.getByTestId('online').textContent).toBe('true');
  });

  it('handles user_offline message', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'presence_list', server_id: 's1', users: [{ user_id: 'u1' }] }) });
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'user_offline', server_id: 's1', user_id: 'u1' }) });
    });
    expect(screen.getByTestId('online').textContent).toBe('false');
  });

  it('handles auth_error message', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'authenticated' }) });
      mockWsInstance.onmessage({ data: JSON.stringify({ type: 'auth_error', reason: 'invalid' }) });
    });
    expect(screen.getByTestId('authenticated').textContent).toBe('false');
  });

  it('sendMessage works when connected', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
    });

    const sendBtn = screen.getByText('send');
    act(() => { sendBtn.click(); });
    expect(mockWsInstance.send).toHaveBeenCalledWith(JSON.stringify({ type: 'test' }));
  });

  it('isUserOnline returns false for unknown server', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    expect(screen.getByTestId('online').textContent).toBe('false');
  });

  it('getOnlineUsersForServer returns empty for unknown server', () => {
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    expect(screen.getByTestId('online-users').textContent).toBe('[]');
  });

  it('handles JSON parse error gracefully', () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
      mockWsInstance.onmessage({ data: 'not json' });
    });
    expect(consoleSpy).toHaveBeenCalled();
    consoleSpy.mockRestore();
  });

  it('sets isConnected false on close', () => {
    vi.useFakeTimers();
    render(
      <WebSocketProvider>
        <TestConsumer />
      </WebSocketProvider>
    );
    act(() => {
      mockWsInstance.onopen();
    });
    expect(screen.getByTestId('connected').textContent).toBe('true');
    act(() => {
      mockWsInstance.onclose();
    });
    expect(screen.getByTestId('connected').textContent).toBe('false');
    vi.useRealTimers();
  });
});
