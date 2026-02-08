import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';

const mockReplace = vi.fn();

vi.mock('next/navigation', () => ({
  useParams: () => ({ id: 's1' }),
  useRouter: () => ({ replace: mockReplace }),
}));

let mockServerContext = { channels: [], loading: true };

vi.mock('./layout', () => ({
  useServer: () => mockServerContext,
}));

import ServerPage from './page';

describe('ServerPage', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockServerContext = { channels: [], loading: true };
  });

  it('shows loading spinner when loading', () => {
    mockServerContext = { channels: [], loading: true };
    render(<ServerPage />);
    expect(document.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('redirects to first channel when channels exist', () => {
    mockServerContext = { channels: [{ id: 'c1', name: 'general' }], loading: false };
    render(<ServerPage />);
    expect(mockReplace).toHaveBeenCalledWith('/server/s1/c1');
  });

  it('shows empty state when no channels', () => {
    mockServerContext = { channels: [], loading: false };
    render(<ServerPage />);
    expect(screen.getByText('Aucun salon pour le moment')).toBeInTheDocument();
  });

  it('shows spinner when loading with channels', () => {
    mockServerContext = { channels: [{ id: 'c1' }], loading: true };
    render(<ServerPage />);
    expect(document.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('redirects to first of multiple channels', () => {
    mockServerContext = { channels: [{ id: 'c1' }, { id: 'c2' }], loading: false };
    render(<ServerPage />);
    expect(mockReplace).toHaveBeenCalledWith('/server/s1/c1');
  });

  it('renders svg icon in empty state', () => {
    mockServerContext = { channels: [], loading: false };
    render(<ServerPage />);
    expect(document.querySelector('svg')).toBeInTheDocument();
  });
});
