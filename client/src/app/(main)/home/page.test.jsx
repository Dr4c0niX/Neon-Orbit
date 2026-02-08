import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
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

vi.mock('@/components/serverlist/solarsystem/SolarSystem', () => ({
  default: ({ servers }) => <div data-testid="solar-system">{servers.map(s => <span key={s.id}>{s.name}</span>)}</div>
}));

vi.mock('@/components/serverlist/list/ServerList', () => ({
  default: ({ servers }) => <div data-testid="server-list">{servers.map(s => <span key={s.id}>{s.name}</span>)}</div>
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
      expect(screen.getAllByText('Vide Sideral').length).toBeGreaterThan(0);
    });
  });

  it('renders UserCard', async () => {
    render(<HomePage />);
    await waitFor(() => {
      const userCards = screen.getAllByTestId('user-card');
      expect(userCards.length).toBeGreaterThan(0);
    });
  });

  it('renders JoinServerCard', async () => {
    render(<HomePage />);
    await waitFor(() => {
      const joinCards = screen.getAllByTestId('join-server');
      expect(joinCards.length).toBeGreaterThan(0);
    });
  });

  it('renders CreateServerCard', async () => {
    render(<HomePage />);
    await waitFor(() => {
      const createCards = screen.getAllByTestId('create-server');
      expect(createCards.length).toBeGreaterThan(0);
    });
  });

  it('renders server list when servers exist', async () => {
    serversApi.list.mockResolvedValue([
      { id: 's1', name: 'Server1', icon_url: '/test.png' },
      { id: 's2', name: 'Server2', icon_url: '/test2.png' },
    ]);
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getAllByText('Server1').length).toBeGreaterThan(0);
    });
  });

  it('renders server names', async () => {
    serversApi.list.mockResolvedValue([
      { id: 's1', name: 'Server1', icon_url: '/test.png' },
    ]);
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getAllByText('Server1').length).toBeGreaterThan(0);
    });
  });

  it('handles API error gracefully', async () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    serversApi.list.mockRejectedValue(new Error('fail'));
    render(<HomePage />);
    await waitFor(() => {
      expect(screen.getAllByText('Vide Sideral').length).toBeGreaterThan(0);
    });
    consoleSpy.mockRestore();
  });
});
