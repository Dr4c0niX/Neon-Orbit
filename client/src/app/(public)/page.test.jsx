import { describe, it, expect, vi, beforeEach } from 'vitest';
import React from 'react';
import { render, screen } from '@testing-library/react';
import Home from './page';

let mockUser = null;

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({ user: mockUser })
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, style, ...props }) => <div className={className} style={style} {...props}>{children}</div>,
    nav: ({ children, className, ...props }) => <nav className={className} {...props}>{children}</nav>,
    button: ({ children, className, ...props }) => <button className={className} {...props}>{children}</button>,
    h1: ({ children, className, style, ...props }) => <h1 className={className} style={style} {...props}>{children}</h1>,
    p: ({ children, className, ...props }) => <p className={className} {...props}>{children}</p>
  }
}));

vi.mock('next/link', () => ({
  default: ({ children, href, className }) => <a href={href} className={className}>{children}</a>
}));

describe('Home Page', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockUser = null;
  });

  it('renders the main title', () => {
    render(<Home />);
    expect(screen.getByText('Neon Orbit')).toBeInTheDocument();
  });

  it('renders the description', () => {
    render(<Home />);
    expect(screen.getByText(/Un espace numérique/)).toBeInTheDocument();
  });

  it('renders login button', () => {
    render(<Home />);
    expect(screen.getByText('Se connecter')).toBeInTheDocument();
  });

  it('renders register button', () => {
    render(<Home />);
    expect(screen.getByText("S'inscrire")).toBeInTheDocument();
  });

  it('renders ORBIT logo text', () => {
    render(<Home />);
    expect(screen.getByText('ORBIT')).toBeInTheDocument();
  });

  it('renders Open Orbit button', () => {
    render(<Home />);
    expect(screen.getByText('Open Orbit')).toBeInTheDocument();
  });

  it('links to login when not authenticated', () => {
    mockUser = null;
    render(<Home />);
    const openOrbitLink = screen.getByText('Open Orbit').closest('a');
    expect(openOrbitLink).toHaveAttribute('href', '/login');
  });

  it('links to home when authenticated', () => {
    mockUser = { id: 1, username: 'testuser' };
    render(<Home />);
    const openOrbitLink = screen.getByText('Open Orbit').closest('a');
    expect(openOrbitLink).toHaveAttribute('href', '/home');
  });

  it('renders system status', () => {
    render(<Home />);
    expect(screen.getByText(/System Status/)).toBeInTheDocument();
  });

  it('renders Online status', () => {
    render(<Home />);
    expect(screen.getByText('Online')).toBeInTheDocument();
  });

  it('renders version text', () => {
    render(<Home />);
    expect(screen.getByText(/v1.0/)).toBeInTheDocument();
  });

  it('renders main element', () => {
    render(<Home />);
    expect(document.querySelector('main')).toBeInTheDocument();
  });

  it('renders nav element', () => {
    render(<Home />);
    expect(document.querySelector('nav')).toBeInTheDocument();
  });
});
