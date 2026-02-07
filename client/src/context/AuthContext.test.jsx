import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import React from 'react';
import { render, screen, waitFor, act } from '@testing-library/react';
import { AuthProvider, useAuth } from './AuthContext';
import { authApi } from '@/services/api';

vi.mock('@/services/api', () => ({
  authApi: {
    login: vi.fn(),
    register: vi.fn(),
    me: vi.fn(),
    logout: vi.fn()
  }
}));

let store = {};
const localStorageMock = {
  getItem: vi.fn((key) => store[key] || null),
  setItem: vi.fn((key, value) => { store[key] = value; }),
  removeItem: vi.fn((key) => { delete store[key]; }),
  clear: vi.fn(() => { store = {}; }),
};
Object.defineProperty(window, 'localStorage', { value: localStorageMock });

const TestComponent = () => {
  const { user, loading, login, register, logout } = useAuth();
  return (
    <div>
      <div data-testid="loading">{loading ? 'loading' : 'not-loading'}</div>
      <div data-testid="user">{user ? user.username : 'no-user'}</div>
      <button data-testid="login" onClick={() => login('test@test.com', 'password')}>Login</button>
      <button data-testid="register" onClick={() => register('test@test.com', 'testuser', 'password', null)}>Register</button>
      <button data-testid="logout" onClick={() => logout()}>Logout</button>
    </div>
  );
};

describe('AuthContext', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    store = {};
  });

  afterEach(() => {
    store = {};
  });

  it('provides initial loading state', () => {
    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );
    expect(screen.getByTestId('loading')).toHaveTextContent('loading');
  });

  it('sets loading to false when no token', async () => {
    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );
    await waitFor(() => {
      expect(screen.getByTestId('loading')).toHaveTextContent('not-loading');
    });
  });

  it('provides null user initially', async () => {
    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );
    await waitFor(() => {
      expect(screen.getByTestId('user')).toHaveTextContent('no-user');
    });
  });

  it('loads user from token on mount', async () => {
    store['token'] = 'test-token';
    authApi.me.mockResolvedValue({ id: 1, username: 'testuser' });

    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );

    await waitFor(() => {
      expect(screen.getByTestId('user')).toHaveTextContent('testuser');
    });
  });

  it('removes token on failed auth check', async () => {
    store['token'] = 'invalid-token';
    authApi.me.mockRejectedValue(new Error('Invalid token'));

    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );

    await waitFor(() => {
      expect(store['token']).toBeUndefined();
    });
  });

  it('login stores token and sets user', async () => {
    authApi.login.mockResolvedValue({ token: 'new-token' });
    authApi.me.mockResolvedValue({ id: 1, username: 'loggeduser' });

    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );

    await waitFor(() => {
      expect(screen.getByTestId('loading')).toHaveTextContent('not-loading');
    });

    await act(async () => {
      screen.getByTestId('login').click();
    });

    await waitFor(() => {
      expect(store['token']).toBe('new-token');
      expect(screen.getByTestId('user')).toHaveTextContent('loggeduser');
    });
  });

  it('register calls authApi.register', async () => {
    authApi.register.mockResolvedValue({});
    authApi.login.mockResolvedValue({ token: 'new-token' });
    authApi.me.mockResolvedValue({ id: 1, username: 'newuser' });

    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );

    await waitFor(() => {
      expect(screen.getByTestId('loading')).toHaveTextContent('not-loading');
    });

    await act(async () => {
      screen.getByTestId('register').click();
    });

    await waitFor(() => {
      expect(authApi.register).toHaveBeenCalled();
    });
  });

  it('logout clears token and user', async () => {
    store['token'] = 'test-token';
    authApi.me.mockResolvedValue({ id: 1, username: 'testuser' });
    authApi.logout.mockResolvedValue({});

    render(
      <AuthProvider>
        <TestComponent />
      </AuthProvider>
    );

    await waitFor(() => {
      expect(screen.getByTestId('user')).toHaveTextContent('testuser');
    });

    await act(async () => {
      screen.getByTestId('logout').click();
    });

    await waitFor(() => {
      expect(store['token']).toBeUndefined();
      expect(screen.getByTestId('user')).toHaveTextContent('no-user');
    });
  });

  it('useAuth returns null when used outside provider', () => {
    const NullTest = () => {
      const auth = useAuth();
      return <div data-testid="auth">{auth === null ? 'null' : 'not-null'}</div>;
    };

    render(<NullTest />);
    expect(screen.getByTestId('auth')).toHaveTextContent('null');
  });

  it('provides children correctly', () => {
    render(
      <AuthProvider>
        <div data-testid="child">Child Content</div>
      </AuthProvider>
    );
    expect(screen.getByTestId('child')).toHaveTextContent('Child Content');
  });
});
