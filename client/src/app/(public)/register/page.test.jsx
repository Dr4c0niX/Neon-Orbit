import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import React from 'react';
import { render, screen, fireEvent, waitFor, act } from '@testing-library/react';
import Register from './page';

const mockPush = vi.fn();
vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: mockPush })
}));

const mockRegister = vi.fn();
let mockUser = null;
let mockLoading = false;

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({
    register: mockRegister,
    user: mockUser,
    loading: mockLoading
  })
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, ...props }) => <div className={className} {...props}>{children}</div>,
    form: ({ children, className, onSubmit, ...props }) => <form className={className} onSubmit={onSubmit} {...props}>{children}</form>
  }
}));

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

vi.mock('next/image', () => ({
  default: ({ src, alt, width, height, className }) => <img src={src} alt={alt} width={width} height={height} className={className} />
}));

describe('Register Page', () => {
  let originalFileReader;

  beforeEach(() => {
    vi.clearAllMocks();
    mockUser = null;
    mockLoading = false;
    originalFileReader = global.FileReader;
  });

  afterEach(() => {
    global.FileReader = originalFileReader;
  });

  it('renders registration form', () => {
    render(<Register />);
    expect(screen.getByText('Inscription')).toBeInTheDocument();
  });

  it('renders email input', () => {
    render(<Register />);
    expect(screen.getByPlaceholderText('votre@email.com')).toBeInTheDocument();
  });

  it('renders username input', () => {
    render(<Register />);
    expect(screen.getByPlaceholderText('neonorbit67')).toBeInTheDocument();
  });

  it('renders password inputs', () => {
    render(<Register />);
    const passwordInputs = screen.getAllByPlaceholderText('••••••••');
    expect(passwordInputs.length).toBe(2);
  });

  it('renders submit button', () => {
    render(<Register />);
    expect(screen.getByRole('button', { name: 'Créer mon compte' })).toBeInTheDocument();
  });

  it('renders link to login page', () => {
    render(<Register />);
    expect(screen.getByText('Se connecter')).toBeInTheDocument();
  });

  it('shows loading spinner when loading', () => {
    mockLoading = true;
    render(<Register />);
    expect(document.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('redirects when user is authenticated', async () => {
    mockUser = { id: 1, username: 'test' };
    mockLoading = false;
    render(<Register />);
    await waitFor(() => {
      expect(mockPush).toHaveBeenCalledWith('/home');
    });
  });

  it('shows error when passwords do not match', async () => {
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'different' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Les mots de passe ne correspondent pas')).toBeInTheDocument();
    });
  });

  it('shows error when password is too short', async () => {
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: '12345' } });
    fireEvent.change(confirmInput, { target: { value: '12345' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Le mot de passe doit contenir au moins 6 caractères')).toBeInTheDocument();
    });
  });

  it('handles successful registration', async () => {
    mockRegister.mockResolvedValue({ id: 1 });
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(mockRegister).toHaveBeenCalledWith('test@test.com', 'testuser', 'password123', null, '');
    });
  });

  it('redirects after successful registration', async () => {
    mockRegister.mockResolvedValue({ id: 1 });
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(mockPush).toHaveBeenCalledWith('/home');
    });
  });

  it('shows error for duplicate username', async () => {
    mockRegister.mockRejectedValue({ response: { data: { error: 'Username already exists' } } });
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'existinguser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText("Ce nom d'utilisateur est déjà pris")).toBeInTheDocument();
    });
  });

  it('shows error for duplicate email', async () => {
    mockRegister.mockRejectedValue({ response: { data: { error: 'Email already exists' } } });
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'existing@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Cet email est déjà pris')).toBeInTheDocument();
    });
  });

  it('shows generic error for unknown errors', async () => {
    mockRegister.mockRejectedValue({ response: { data: { error: 'Unknown' } } });
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText("Une erreur est survenue lors de l'inscription")).toBeInTheDocument();
    });
  });

  it('shows loading state during submission', async () => {
    let resolveRegister;
    mockRegister.mockImplementation(() => new Promise(resolve => { resolveRegister = resolve; }));
    render(<Register />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('neonorbit67'), { target: { value: 'testuser' } });
    const [passwordInput, confirmInput] = screen.getAllByPlaceholderText('••••••••');
    fireEvent.change(passwordInput, { target: { value: 'password123' } });
    fireEvent.change(confirmInput, { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Création...')).toBeInTheDocument();
    });
    await act(async () => { resolveRegister({ id: 1 }); });
  });

  it('renders subtitle text', () => {
    render(<Register />);
    expect(screen.getByText('Rejoignez votre orbite')).toBeInTheDocument();
  });

  it('handles avatar file selection', async () => {
    class MockFileReader {
      constructor() { this.result = 'data:image/png;base64,test'; this.onloadend = null; }
      readAsDataURL() { setTimeout(() => { if (this.onloadend) this.onloadend(); }, 0); }
    }
    global.FileReader = MockFileReader;

    render(<Register />);
    const fileInput = document.getElementById('avatar-upload');
    const file = new File(['test'], 'avatar.png', { type: 'image/png' });

    await act(async () => {
      fireEvent.change(fileInput, { target: { files: [file] } });
    });

    await waitFor(() => {
      const img = document.querySelector('img[alt="Avatar preview"]');
      expect(img).toBeInTheDocument();
    });
  });
});
