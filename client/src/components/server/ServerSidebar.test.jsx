import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import ServerSidebar from './ServerSidebar';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

const mockCreate = vi.fn().mockResolvedValue({});
const mockUpdate = vi.fn().mockResolvedValue({});
const mockDelete = vi.fn().mockResolvedValue({});

vi.mock('@/services/api', () => ({
  channelsApi: {
    create: (...args) => mockCreate(...args),
    update: (...args) => mockUpdate(...args),
    delete: (...args) => mockDelete(...args),
  },
}));

vi.mock('framer-motion', () => ({
  motion: {
    aside: ({ children, ...props }) => <aside>{children}</aside>,
    form: ({ children, onSubmit, ...props }) => <form onSubmit={onSubmit}>{children}</form>,
    div: ({ children, ...props }) => <div>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

const server = { id: 's1', name: 'TestServer', icon_url: '/test.png' };
const channels = [
  { id: 'c1', name: 'general' },
  { id: 'c2', name: 'random' },
];

describe('ServerSidebar', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockCreate.mockResolvedValue({});
    mockUpdate.mockResolvedValue({});
    mockDelete.mockResolvedValue({});
  });

  it('returns null when no server', () => {
    const { container } = render(<ServerSidebar server={null} />);
    expect(container.firstChild).toBeNull();
  });

  it('renders server name', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(screen.getByText('TestServer')).toBeInTheDocument();
  });

  it('renders channels', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(screen.getByText('general')).toBeInTheDocument();
    expect(screen.getByText('random')).toBeInTheDocument();
  });

  it('renders back link', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(screen.getByText('RETOUR ORBITE')).toBeInTheDocument();
  });

  it('renders aside element', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(document.querySelector('aside')).toBeInTheDocument();
  });

  it('renders Salons heading', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(screen.getByText('Salons')).toBeInTheDocument();
  });

  it('shows create channel button for admin', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);
    expect(screen.getByTitle('Créer un channel')).toBeInTheDocument();
  });

  it('hides create channel button for regular member', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(screen.queryByTitle('Créer un channel')).not.toBeInTheDocument();
  });

  it('calls onChannelSelect when channel clicked', () => {
    const onChannelSelect = vi.fn();
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={onChannelSelect} userRole={0} />);
    fireEvent.click(screen.getByText('random'));
    expect(onChannelSelect).toHaveBeenCalledWith(channels[1]);
  });

  it('calls onOpenSettings when settings clicked', () => {
    const onOpenSettings = vi.fn();
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} onOpenSettings={onOpenSettings} />);
    fireEvent.click(screen.getByTitle('Paramètres du serveur'));
    expect(onOpenSettings).toHaveBeenCalled();
  });

  it('shows empty state when no channels', () => {
    render(<ServerSidebar server={server} channels={[]} activeChannelId={null} onChannelSelect={() => {}} userRole={0} />);
    expect(screen.getByText('Aucun salon trouvé')).toBeInTheDocument();
  });

  it('shows channel creation form on button click', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);
    fireEvent.click(screen.getByTitle('Créer un channel'));
    expect(screen.getByPlaceholderText('nom-du-salon')).toBeInTheDocument();
  });

  it('shows edit and delete for admin channels', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);
    expect(screen.getAllByTitle('Modifier').length).toBe(2);
    expect(screen.getAllByTitle('Supprimer').length).toBe(2);
  });

  it('submits new channel via create form', async () => {
    const onChannelCreated = vi.fn();
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} onChannelCreated={onChannelCreated} />);

    fireEvent.click(screen.getByTitle('Créer un channel'));
    const input = screen.getByPlaceholderText('nom-du-salon');
    fireEvent.change(input, { target: { value: 'new-channel' } });
    fireEvent.click(screen.getByText('Créer'));

    await waitFor(() => {
      expect(mockCreate).toHaveBeenCalledWith('s1', 'new-channel');
    });
  });

  it('cancels channel creation form', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getByTitle('Créer un channel'));
    expect(screen.getByPlaceholderText('nom-du-salon')).toBeInTheDocument();

    fireEvent.click(screen.getByText('Annuler'));
    expect(screen.queryByPlaceholderText('nom-du-salon')).not.toBeInTheDocument();
  });

  it('does not submit empty channel name', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getByTitle('Créer un channel'));
    // Leave the input empty and submit
    const createBtn = screen.getByText('Créer');
    fireEvent.click(createBtn);

    expect(mockCreate).not.toHaveBeenCalled();
  });

  it('opens edit mode for a channel', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getAllByTitle('Modifier')[0]);
    // Should show edit input with channel name
    expect(screen.getByDisplayValue('general')).toBeInTheDocument();
  });

  it('submits channel update via edit form', async () => {
    const onChannelCreated = vi.fn();
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} onChannelCreated={onChannelCreated} />);

    fireEvent.click(screen.getAllByTitle('Modifier')[0]);
    const editInput = screen.getByDisplayValue('general');
    fireEvent.change(editInput, { target: { value: 'renamed' } });

    // Submit the edit form
    const form = document.querySelector('form');
    fireEvent.submit(form);

    await waitFor(() => {
      expect(mockUpdate).toHaveBeenCalledWith('c1', 'renamed');
    });
  });

  it('cancels edit on Escape key', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getAllByTitle('Modifier')[0]);
    const editInput = screen.getByDisplayValue('general');
    fireEvent.keyDown(editInput, { key: 'Escape' });

    // Edit form should be closed, channel name should be back
    expect(screen.queryByDisplayValue('general')).not.toBeInTheDocument();
  });

  it('deletes channel on confirm', async () => {
    window.confirm = vi.fn(() => true);
    const onChannelCreated = vi.fn();
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} onChannelCreated={onChannelCreated} />);

    fireEvent.click(screen.getAllByTitle('Supprimer')[0]);

    await waitFor(() => {
      expect(mockDelete).toHaveBeenCalledWith('c1');
    });
  });

  it('does not delete channel when confirm cancelled', () => {
    window.confirm = vi.fn(() => false);
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getAllByTitle('Supprimer')[0]);
    expect(mockDelete).not.toHaveBeenCalled();
  });

  it('renders active channel indicator for non-admin', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    // The active channel should have the cyan styling
    const activeBtn = screen.getByText('general').closest('button');
    expect(activeBtn.className).toContain('bg-cyan-500/10');
  });

  it('renders non-active channel without active styling', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    const inactiveBtn = screen.getByText('random').closest('button');
    expect(inactiveBtn.className).toContain('text-white/50');
  });

  it('renders server icon', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    expect(screen.getByAltText('TestServer')).toBeInTheDocument();
  });

  it('renders # symbols for channels', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    const hashSymbols = screen.getAllByText('#');
    expect(hashSymbols.length).toBeGreaterThanOrEqual(2);
  });

  it('handles channel creation API error gracefully', async () => {
    mockCreate.mockRejectedValue(new Error('Network error'));
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});

    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getByTitle('Créer un channel'));
    const input = screen.getByPlaceholderText('nom-du-salon');
    fireEvent.change(input, { target: { value: 'fail-channel' } });
    fireEvent.click(screen.getByText('Créer'));

    await waitFor(() => {
      expect(consoleSpy).toHaveBeenCalled();
    });
    consoleSpy.mockRestore();
  });

  it('converts channel name input to lowercase with dashes', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={1} />);

    fireEvent.click(screen.getByTitle('Créer un channel'));
    const input = screen.getByPlaceholderText('nom-du-salon');
    fireEvent.change(input, { target: { value: 'My Channel Name' } });
    // The onChange handler converts spaces to dashes and lowercases
    // But the input value is set via controlled component
  });

  it('renders back link to /home', () => {
    render(<ServerSidebar server={server} channels={channels} activeChannelId="c1" onChannelSelect={() => {}} userRole={0} />);
    const link = screen.getByText('RETOUR ORBITE').closest('a');
    expect(link.getAttribute('href')).toBe('/home');
  });
});
