import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor, fireEvent } from '@testing-library/react';
import HomePage from './page';

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, onClick, ...props }) => <div onClick={onClick}>{children}</div>,
    button: ({ children, ...props }) => <button>{children}</button>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

vi.mock('@/components/UserCard', () => ({
  default: () => <div data-testid="user-card">UserCard</div>
}));

vi.mock('@/components/CreateServerCard', () => ({
  default: () => <div data-testid="create-server">CreateServer</div>
}));

vi.mock('@/components/JoinServerCard', () => ({
  default: () => <div data-testid="join-server">JoinServer</div>
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/services/api', () => ({
  serversApi: {
    list: vi.fn().mockResolvedValue([]),
  },
}));

describe('HomePage', () => {
  let serversApi;

  beforeEach(async () => {
    vi.clearAllMocks();
    const mod = await import('@/services/api');
    serversApi = mod.serversApi;
    serversApi.list.mockResolvedValue([]);
  });

  it('shows loading spinner initially', () => {
    serversApi.list.mockImplementation(() => new Promise(() => {}));
    const { container } = render(<HomePage />);
    expect(container.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('shows empty state when no servers', async () => {
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByText(/AUCUNE PLANÈTE DÉTECTÉE/)).toBeInTheDocument();
    });
  });

  it('renders UserCard', async () => {
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByTestId('user-card')).toBeInTheDocument();
    });
  });

  it('renders JoinServerCard', async () => {
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByTestId('join-server')).toBeInTheDocument();
    });
  });

  it('renders CreateServerCard', async () => {
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByTestId('create-server')).toBeInTheDocument();
    });
  });

  it('renders servers in circular gallery', async () => {
    serversApi.list.mockResolvedValue([
      { id: 's1', name: 'Server1', icon_url: '/test.png' },
      { id: 's2', name: 'Server2', icon_url: '/test2.png' },
    ]);
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByText('Server1')).toBeInTheDocument();
    });
  });

  it('renders ENTRER button when servers exist', async () => {
    serversApi.list.mockResolvedValue([
      { id: 's1', name: 'Server1', icon_url: '/test.png' },
    ]);
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByText('ENTRER')).toBeInTheDocument();
    });
  });

  it('shows active server name', async () => {
    serversApi.list.mockResolvedValue([
      { id: 's1', name: 'Server1', icon_url: '/test.png' },
    ]);
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByText('Server1')).toBeInTheDocument();
    });
  });

  it('handles API error gracefully', async () => {
    serversApi.list.mockRejectedValue(new Error('fail'));
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getByText(/AUCUNE PLANÈTE DÉTECTÉE/)).toBeInTheDocument();
    });
  });
});
