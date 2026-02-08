import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import InviteManagement from './InviteManagement';

vi.mock('framer-motion', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

vi.mock('@/services/api', () => ({
  linksApi: {
    list: vi.fn().mockResolvedValue([]),
    create: vi.fn().mockResolvedValue({ id: 'l1', code: 'NEWCODE' }),
    delete: vi.fn().mockResolvedValue({}),
    regenerate: vi.fn().mockResolvedValue({ id: 'l1', code: 'REGEN1' }),
  },
}));

describe('InviteManagement', () => {
  let linksApi;

  beforeEach(async () => {
    vi.clearAllMocks();
    const mod = await import('@/services/api');
    linksApi = mod.linksApi;
    linksApi.list.mockResolvedValue([]);
  });

  it('shows restricted access for non-admin', () => {
    render(<InviteManagement serverId="s1" userRole={0} />);
    expect(screen.getByText('Accès restreint')).toBeInTheDocument();
  });

  it('shows loading spinner initially', () => {
    linksApi.list.mockImplementation(() => new Promise(() => {}));
    const { container } = render(<InviteManagement serverId="s1" userRole={1} />);
    expect(container.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('shows empty state when no links', async () => {
    render(<InviteManagement serverId="s1" userRole={1} />);
    await waitFor(() => {
      expect(screen.getByText("Aucun lien d'invitation")).toBeInTheDocument();
    });
  });

  it('shows create button', async () => {
    render(<InviteManagement serverId="s1" userRole={1} />);
    await waitFor(() => {
      expect(screen.getByText('Nouveau lien')).toBeInTheDocument();
    });
  });

  it('displays links after loading', async () => {
    linksApi.list.mockResolvedValue([{ id: 'l1', code: 'ABC123' }]);
    render(<InviteManagement serverId="s1" userRole={2} />);
    await waitFor(() => {
      expect(screen.getByText('ABC123')).toBeInTheDocument();
    });
  });

  it('creates a new link', async () => {
    render(<InviteManagement serverId="s1" userRole={1} />);
    await waitFor(() => {
      expect(screen.getByText('Nouveau lien')).toBeInTheDocument();
    });
    fireEvent.click(screen.getByText('Nouveau lien'));
    await waitFor(() => {
      expect(linksApi.create).toHaveBeenCalledWith('s1');
    });
  });

  it('renders info message', async () => {
    render(<InviteManagement serverId="s1" userRole={1} />);
    await waitFor(() => {
      expect(screen.getByText(/Partagez le code d'invitation/)).toBeInTheDocument();
    });
  });

  it('shows error on list fetch failure', async () => {
    linksApi.list.mockRejectedValue(new Error('fail'));
    render(<InviteManagement serverId="s1" userRole={1} />);
    await waitFor(() => {
      expect(screen.getByText("Impossible de charger les liens d'invitation")).toBeInTheDocument();
    });
  });
});
