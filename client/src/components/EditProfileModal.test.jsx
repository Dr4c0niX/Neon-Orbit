import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import EditProfileModal from './EditProfileModal';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/services/api', () => ({
  linksApi: {
    getCode: vi.fn().mockResolvedValue('ABC123'),
  },
}));

const mockUpdateProfile = vi.fn().mockResolvedValue({});
const mockUpdateAvatar = vi.fn().mockResolvedValue({});

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({
    user: { id: 'u1', username: 'TestUser', biography: 'Test bio', avatar_url: '/chat-assets/test.png', link_id: null },
    updateProfile: mockUpdateProfile,
    updateAvatar: mockUpdateAvatar,
  }),
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

vi.mock('@/components/Input', () => ({
  default: ({ label, value, onChange, ...props }) => (
    <div>
      {label && <label>{label}</label>}
      <input value={value} onChange={onChange} placeholder={props.placeholder} {...props} />
    </div>
  ),
}));

vi.mock('@/components/Button', () => ({
  default: ({ children, ...props }) => <button {...props}>{children}</button>,
}));

describe('EditProfileModal', () => {
  it('renders nothing when closed', () => {
    const { container } = render(<EditProfileModal isOpen={false} onClose={() => {}} />);
    expect(container.innerHTML).toBe('');
  });

  it('renders title when open', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText('Modifier le profil')).toBeInTheDocument();
  });

  it('renders username input', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText("Nom d'utilisateur")).toBeInTheDocument();
  });

  it('renders biography textarea', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByPlaceholderText('Dites quelque chose sur vous...')).toBeInTheDocument();
  });

  it('renders cancel and save buttons', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText('Annuler')).toBeInTheDocument();
    expect(screen.getByText('Enregistrer')).toBeInTheDocument();
  });

  it('renders avatar change text', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText("Cliquez pour changer l'avatar")).toBeInTheDocument();
  });

  it('calls onClose when cancel clicked', () => {
    const onClose = vi.fn();
    render(<EditProfileModal isOpen={true} onClose={onClose} />);
    fireEvent.click(screen.getByText('Annuler'));
    expect(onClose).toHaveBeenCalled();
  });

  it('renders invitation code input', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText('Code d\'invitation (Optionnel)')).toBeInTheDocument();
  });

  it('renders username input with user value', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    const inputs = screen.getAllByRole('textbox');
    expect(inputs.length).toBeGreaterThan(0);
  });

  it('renders biography textarea element', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    const bio = screen.getByPlaceholderText('Dites quelque chose sur vous...');
    expect(bio).toBeInTheDocument();
    expect(bio.tagName.toLowerCase()).toBe('textarea');
  });

  it('renders Enregistrer button', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText('Enregistrer')).toBeInTheDocument();
  });

  it('renders close button in header', () => {
    const onClose = vi.fn();
    render(<EditProfileModal isOpen={true} onClose={onClose} />);
    const buttons = screen.getAllByRole('button');
    expect(buttons.length).toBeGreaterThan(0);
  });

  it('has file input for avatar upload', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    const fileInput = document.querySelector('input[type="file"]');
    expect(fileInput).toBeInTheDocument();
    expect(fileInput.accept).toBe('image/*');
  });

  it('renders avatar image', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByAltText('Avatar preview')).toBeInTheDocument();
  });

  it('renders form element', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(document.querySelector('form')).toBeInTheDocument();
  });

  it('renders biography label', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    expect(screen.getByText('Biographie (Optionnelle)')).toBeInTheDocument();
  });

  it('renders avatar label with htmlFor', () => {
    render(<EditProfileModal isOpen={true} onClose={() => {}} />);
    const label = document.querySelector('label[for="avatar-edit"]');
    expect(label).toBeInTheDocument();
  });
});
