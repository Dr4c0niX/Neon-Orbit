import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import MembersSidebar from './MembersSidebar';

vi.mock('next/navigation', () => ({
  useParams: () => ({ id: 's1' }),
}));

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('framer-motion', () => ({
  motion: {
    aside: ({ children }) => <aside>{children}</aside>,
  },
}));

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({
    user: { id: 'u1', username: 'Me' },
  }),
}));

vi.mock('@/context/WebSocketContext', () => ({
  useWebSocket: () => ({
    isUserOnline: (serverId, userId) => userId === 'u1' || userId === 'u2',
  }),
}));

vi.mock('@/services/api', () => ({
  membersApi: {
    list: vi.fn().mockResolvedValue([]),
  },
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/components/UserProfileModal', () => ({
  default: ({ isOpen }) => isOpen ? <div data-testid="profile-modal">ProfileModal</div> : null
}));

const members = [
  { user_id: 'u1', username: 'Owner', role: 2, avatar_url: null },
  { user_id: 'u2', username: 'Admin', role: 1, avatar_url: null },
  { user_id: 'u3', username: 'Member', role: 0, avatar_url: null },
];

describe('MembersSidebar', () => {
  it('renders member count', () => {
    render(<MembersSidebar serverId="s1" userRole={0} members={members} />);
    expect(screen.getByText(/Équipage — 3/)).toBeInTheDocument();
  });

  it('renders online section', () => {
    render(<MembersSidebar serverId="s1" userRole={0} members={members} />);
    expect(screen.getByText(/En ligne — 2/)).toBeInTheDocument();
  });

  it('renders offline section', () => {
    render(<MembersSidebar serverId="s1" userRole={0} members={members} />);
    expect(screen.getByText(/Hors ligne — 1/)).toBeInTheDocument();
  });

  it('renders member usernames', () => {
    render(<MembersSidebar serverId="s1" userRole={0} members={members} />);
    expect(screen.getByText('Owner')).toBeInTheDocument();
    expect(screen.getByText('Admin')).toBeInTheDocument();
    expect(screen.getByText('Member')).toBeInTheDocument();
  });

  it('renders Commandant role group for online', () => {
    render(<MembersSidebar serverId="s1" userRole={0} members={members} />);
    expect(screen.getAllByText('Commandant').length).toBeGreaterThan(0);
  });

  it('shows loading state when no members prop', () => {
    const { container } = render(<MembersSidebar serverId="s1" userRole={0} />);
    expect(container.querySelector('.animate-pulse')).toBeInTheDocument();
  });

  it('opens profile modal on member click', () => {
    render(<MembersSidebar serverId="s1" userRole={0} members={members} />);
    fireEvent.click(screen.getByText('Admin'));
    expect(screen.getByTestId('profile-modal')).toBeInTheDocument();
  });
});
