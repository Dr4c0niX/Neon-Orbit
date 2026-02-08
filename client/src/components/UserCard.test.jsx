import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import UserCard from './UserCard';

const mockPush = vi.fn();
const mockLogout = vi.fn();

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: mockPush }),
}));

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({
    user: { id: 'u1', username: 'TestUser', avatar_url: '/chat-assets/user_avatar/test.png' },
    logout: mockLogout,
  }),
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/components/EditProfileModal', () => ({
  default: ({ isOpen }) => isOpen ? <div data-testid="edit-modal">EditModal</div> : null
}));

vi.mock('@/components/UserProfileModal', () => ({
  default: ({ isOpen }) => isOpen ? <div data-testid="profile-modal">ProfileModal</div> : null
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
  },
}));

describe('UserCard', () => {
  it('renders username', () => {
    render(<UserCard />);
    expect(screen.getByText('TestUser')).toBeInTheDocument();
  });

  it('renders avatar image', () => {
    render(<UserCard />);
    expect(screen.getByAltText('TestUser')).toBeInTheDocument();
  });

  it('renders edit button', () => {
    render(<UserCard />);
    expect(screen.getByTitle('Modifier le profil')).toBeInTheDocument();
  });

  it('renders logout button', () => {
    render(<UserCard />);
    expect(screen.getByTitle('Se déconnecter')).toBeInTheDocument();
  });

  it('opens edit modal on edit button click', () => {
    render(<UserCard />);
    fireEvent.click(screen.getByTitle('Modifier le profil'));
    expect(screen.getByTestId('edit-modal')).toBeInTheDocument();
  });

  it('opens profile modal on avatar click', () => {
    render(<UserCard />);
    const avatar = screen.getByAltText('TestUser').closest('.cursor-pointer');
    fireEvent.click(avatar);
    expect(screen.getByTestId('profile-modal')).toBeInTheDocument();
  });

  it('calls logout and redirects on logout click', async () => {
    mockLogout.mockResolvedValue(undefined);
    render(<UserCard />);
    fireEvent.click(screen.getByTitle('Se déconnecter'));
    await vi.waitFor(() => {
      expect(mockLogout).toHaveBeenCalled();
      expect(mockPush).toHaveBeenCalledWith('/login');
    });
  });
});
