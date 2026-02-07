import { describe, it, expect, vi, beforeEach } from 'vitest';
import React from 'react';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import Login from './page';

const mockPush = vi.fn();
vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: mockPush })
}));

const mockLogin = vi.fn();
let mockUser = null;
let mockLoading = false;

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({
    login: mockLogin,
    user: mockUser,
    loading: mockLoading
  })
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, ...props }) => <div className={className} {...props}>{children}</div>,
    nav: ({ children, className, ...props }) => <nav className={className} {...props}>{children}</nav>,
    button: ({ children, className, ...props }) => <button className={className} {...props}>{children}</button>,
    form: ({ children, className, onSubmit, ...props }) => <form className={className} onSubmit={onSubmit} {...props}>{children}</form>,
    p: ({ children, className, ...props }) => <p className={className} {...props}>{children}</p>,
    h1: ({ children, className, ...props }) => <h1 className={className} {...props}>{children}</h1>
  }
}));

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

describe('Login Page', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockUser = null;
    mockLoading = false;
  });

  it('renders login form', () => {
    render(<Login />);
    expect(screen.getByText('Connexion')).toBeInTheDocument();
  });

  it('renders email input', () => {
    render(<Login />);
    expect(screen.getByPlaceholderText('votre@email.com')).toBeInTheDocument();
  });

  it('renders password input', () => {
    render(<Login />);
    expect(screen.getByPlaceholderText('••••••••')).toBeInTheDocument();
  });

  it('renders submit button', () => {
    render(<Login />);
    expect(screen.getByRole('button', { name: 'Se connecter' })).toBeInTheDocument();
  });

  it('renders link to register page', () => {
    render(<Login />);
    expect(screen.getByText("S'inscrire")).toBeInTheDocument();
  });

  it('shows loading spinner when loading', () => {
    mockLoading = true;
    render(<Login />);
    expect(document.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('redirects when user is authenticated', async () => {
    mockUser = { id: 1, username: 'test' };
    mockLoading = false;
    render(<Login />);
    await waitFor(() => {
      expect(mockPush).toHaveBeenCalledWith('/home');
    });
  });

  it('handles form submission', async () => {
    mockLogin.mockResolvedValue({ id: 1 });
    render(<Login />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('••••••••'), { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(mockLogin).toHaveBeenCalledWith('test@test.com', 'password123');
    });
  });

  it('redirects after successful login', async () => {
    mockLogin.mockResolvedValue({ id: 1 });
    render(<Login />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('••••••••'), { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(mockPush).toHaveBeenCalledWith('/home');
    });
  });

  it('shows error for account not found', async () => {
    mockLogin.mockRejectedValue({ response: { data: { error: 'Account not found' } } });
    render(<Login />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('••••••••'), { target: { value: 'password123' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Aucun compte associé à cet email')).toBeInTheDocument();
    });
  });

  it('shows error for invalid password', async () => {
    mockLogin.mockRejectedValue({ response: { data: { error: 'Invalid password' } } });
    render(<Login />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('••••••••'), { target: { value: 'wrongpass' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Mot de passe incorrect')).toBeInTheDocument();
    });
  });

  it('shows generic error for unknown errors', async () => {
    mockLogin.mockRejectedValue({ response: { data: { error: 'Unknown' } } });
    render(<Login />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('••••••••'), { target: { value: 'password' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Email ou mot de passe incorrect')).toBeInTheDocument();
    });
  });

  it('shows loading state during submission', async () => {
    let resolveLogin;
    mockLogin.mockImplementation(() => new Promise(resolve => { resolveLogin = resolve; }));
    render(<Login />);

    fireEvent.change(screen.getByPlaceholderText('votre@email.com'), { target: { value: 'test@test.com' } });
    fireEvent.change(screen.getByPlaceholderText('••••••••'), { target: { value: 'password' } });
    fireEvent.submit(document.querySelector('form'));

    await waitFor(() => {
      expect(screen.getByText('Connexion...')).toBeInTheDocument();
    });
    resolveLogin({ id: 1 });
  });

  it('renders subtitle text', () => {
    render(<Login />);
    expect(screen.getByText('Connectez-vous à votre orbite')).toBeInTheDocument();
  });
});
