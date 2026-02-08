import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import MemberManagement from './MemberManagement';

vi.mock('framer-motion', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/services/api', () => ({
  membersApi: {
    updateRole: vi.fn().mockResolvedValue({}),
    kick: vi.fn().mockResolvedValue({}),
    transferOwnership: vi.fn().mockResolvedValue({}),
  },
}));

const members = [
  { user_id: 'u1', username: 'Owner', role: 2, avatar_url: null },
  { user_id: 'u2', username: 'Admin', role: 1, avatar_url: null },
  { user_id: 'u3', username: 'Member', role: 0, avatar_url: null },
];

describe('MemberManagement', () => {
  it('renders search input', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    expect(screen.getByPlaceholderText('Rechercher un membre...')).toBeInTheDocument();
  });

  it('renders all members', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    expect(screen.getByText('Owner')).toBeInTheDocument();
    expect(screen.getByText('Admin')).toBeInTheDocument();
    expect(screen.getByText('Member')).toBeInTheDocument();
  });

  it('shows role counts', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    expect(screen.getByText(/1 Propriétaire/)).toBeInTheDocument();
    expect(screen.getByText(/1 Admins/)).toBeInTheDocument();
    expect(screen.getByText(/1 Membres/)).toBeInTheDocument();
  });

  it('shows "vous" tag for current user', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    expect(screen.getByText('vous')).toBeInTheDocument();
  });

  it('filters members by search', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    fireEvent.change(screen.getByPlaceholderText('Rechercher un membre...'), { target: { value: 'Admin' } });
    expect(screen.getByText('Admin')).toBeInTheDocument();
    expect(screen.queryByText('Member')).not.toBeInTheDocument();
  });

  it('shows no results message', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    fireEvent.change(screen.getByPlaceholderText('Rechercher un membre...'), { target: { value: 'nonexistent' } });
    expect(screen.getByText('Aucun membre trouvé')).toBeInTheDocument();
  });

  it('shows role labels', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    expect(screen.getByText('Commandant')).toBeInTheDocument();
    expect(screen.getByText('Copilote')).toBeInTheDocument();
    expect(screen.getByText('Astronaute')).toBeInTheDocument();
  });

  it('does not show manage buttons for self', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    const editButtons = screen.queryAllByTitle('Modifier le rôle');
    // Should have edit buttons for u2 and u3 but not u1
    expect(editButtons.length).toBe(2);
  });

  it('opens role editor on edit click', () => {
    render(<MemberManagement members={members} serverId="s1" currentUserId="u1" userRole={2} />);
    const editButtons = screen.getAllByTitle('Modifier le rôle');
    fireEvent.click(editButtons[0]);
    // Should show role buttons
    const roleButtons = screen.getAllByText('Astronaute');
    expect(roleButtons.length).toBeGreaterThan(1);
  });
});
