import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import UserProfileModal from './UserProfileModal';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/services/api', () => ({
  authApi: {
    getUserProfile: vi.fn().mockResolvedValue({
      id: 'u1',
      username: 'TestUser',
      avatar_url: '/chat-assets/user_avatar/test.png',
      biography: 'Test bio',
      link_id: null,
    }),
  },
  linksApi: {
    getCode: vi.fn().mockResolvedValue('ABC123'),
  },
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

const user = {
  id: 'u1',
  username: 'TestUser',
  avatar_url: '/chat-assets/user_avatar/test.png',
  biography: 'Test bio',
};

describe('UserProfileModal', () => {
  it('returns null when no user', () => {
    const { container } = render(<UserProfileModal isOpen={false} onClose={() => {}} user={null} />);
    expect(container.firstChild).toBeNull();
  });

  it('renders username when open', async () => {
    render(<UserProfileModal isOpen={true} onClose={() => {}} user={user} />);
    await waitFor(() => {
      expect(screen.getByText('TestUser')).toBeInTheDocument();
    });
  });

  it('renders biography when available', async () => {
    render(<UserProfileModal isOpen={true} onClose={() => {}} user={user} />);
    await waitFor(() => {
      expect(screen.getByText('Test bio')).toBeInTheDocument();
    });
  });

  it('renders Biographie label', async () => {
    render(<UserProfileModal isOpen={true} onClose={() => {}} user={user} />);
    await waitFor(() => {
      expect(screen.getByText('Biographie')).toBeInTheDocument();
    });
  });

  it('shows loading state initially', async () => {
    const { authApi } = await import('@/services/api');
    authApi.getUserProfile.mockImplementation(() => new Promise(() => {}));
    render(<UserProfileModal isOpen={true} onClose={() => {}} user={user} />);
    // The portal renders to document.body, so query there
    expect(document.body.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('shows server code when user has link_id', async () => {
    const { authApi } = await import('@/services/api');
    authApi.getUserProfile.mockResolvedValue({
      ...user,
      link_id: 'link-1',
    });
    render(<UserProfileModal isOpen={true} onClose={() => {}} user={user} />);
    await waitFor(() => {
      expect(screen.getByText('ABC123')).toBeInTheDocument();
    });
  });

  it('renders close button', async () => {
    render(<UserProfileModal isOpen={true} onClose={() => {}} user={user} />);
    await waitFor(() => {
      const buttons = screen.getAllByRole('button');
      expect(buttons.length).toBeGreaterThan(0);
    });
  });
});
