import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import Layout from './layout';

const mockPush = vi.fn();

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: mockPush }),
}));

vi.mock('@/context/AuthContext', () => ({
  useAuth: vi.fn(),
}));

describe('Main Layout', () => {
  it('shows loading spinner when loading', async () => {
    const { useAuth } = await import('@/context/AuthContext');
    useAuth.mockReturnValue({ user: null, loading: true, logout: vi.fn() });

    const { container } = render(<Layout><div>child</div></Layout>);
    expect(container.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('renders children when authenticated', async () => {
    const { useAuth } = await import('@/context/AuthContext');
    useAuth.mockReturnValue({ user: { id: 'u1' }, loading: false, logout: vi.fn() });

    render(<Layout><div>child content</div></Layout>);
    expect(screen.getByText('child content')).toBeInTheDocument();
  });

  it('redirects to login when not authenticated', async () => {
    const { useAuth } = await import('@/context/AuthContext');
    useAuth.mockReturnValue({ user: null, loading: false, logout: vi.fn() });

    render(<Layout><div>child</div></Layout>);
    expect(mockPush).toHaveBeenCalledWith('/login');
  });

  it('shows spinner when no user even after loading', async () => {
    const { useAuth } = await import('@/context/AuthContext');
    useAuth.mockReturnValue({ user: null, loading: false, logout: vi.fn() });

    const { container } = render(<Layout><div>child</div></Layout>);
    expect(container.querySelector('.animate-spin')).toBeInTheDocument();
  });
});
