import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';

const mockPush = vi.fn();
const mockReplace = vi.fn();
let mockPathname = '/server/s1';

vi.mock('next/navigation', () => ({
  useParams: () => ({ id: 's1' }),
  useRouter: () => ({ push: mockPush, replace: mockReplace }),
  usePathname: () => mockPathname,
}));

vi.mock('@/context/AuthContext', () => ({
  useAuth: () => ({ user: { id: 'u1', username: 'TestUser' } }),
}));

vi.mock('framer-motion', () => ({
  AnimatePresence: ({ children }) => <>{children}</>,
  motion: {
    aside: ({ children }) => <aside>{children}</aside>,
    div: ({ children }) => <div>{children}</div>,
    form: ({ children, onSubmit, ...props }) => <form onSubmit={onSubmit}>{children}</form>,
  },
}));

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />,
}));

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>,
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png',
}));

vi.mock('@/components/server/ServerSidebar', () => ({
  default: ({ server }) => <div data-testid="server-sidebar">{server?.name}</div>,
}));

vi.mock('@/components/server/MembersSidebar', () => ({
  default: () => <div data-testid="members-sidebar">Members</div>,
}));

vi.mock('@/components/server/settings/ServerSettings', () => ({
  default: () => <div data-testid="server-settings">Settings</div>,
}));

vi.mock('@/components/AccessDenied', () => ({
  default: () => <div data-testid="access-denied">Access Denied</div>,
}));

const mockServersGet = vi.fn();
const mockChannelsList = vi.fn();
const mockMembersList = vi.fn();

vi.mock('@/services/api', () => ({
  serversApi: {
    get: (...args) => mockServersGet(...args),
  },
  channelsApi: {
    list: (...args) => mockChannelsList(...args),
  },
  membersApi: {
    list: (...args) => mockMembersList(...args),
  },
}));

import ServerLayout, { useServer } from './layout';

describe('ServerLayout', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockPathname = '/server/s1';
  });

  it('shows loading spinner initially', () => {
    mockServersGet.mockReturnValue(new Promise(() => {}));
    mockChannelsList.mockReturnValue(new Promise(() => {}));
    mockMembersList.mockReturnValue(new Promise(() => {}));

    render(<ServerLayout><div>child</div></ServerLayout>);
    expect(document.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('renders server layout after loading', async () => {
    mockServersGet.mockResolvedValue({ id: 's1', name: 'Test Server' });
    mockChannelsList.mockResolvedValue([{ id: 'c1', name: 'general' }]);
    mockMembersList.mockResolvedValue([{ user_id: 'u1', role: 2 }]);

    render(<ServerLayout><div data-testid="child">child content</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('server-sidebar')).toBeInTheDocument();
    });
  });

  it('renders members sidebar after loading', async () => {
    mockServersGet.mockResolvedValue({ id: 's1', name: 'Test Server' });
    mockChannelsList.mockResolvedValue([]);
    mockMembersList.mockResolvedValue([{ user_id: 'u1', role: 1 }]);

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('members-sidebar')).toBeInTheDocument();
    });
  });

  it('shows access denied on 403 error', async () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockServersGet.mockRejectedValue({ response: { status: 403 } });

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('access-denied')).toBeInTheDocument();
    });
    consoleSpy.mockRestore();
  });

  it('shows access denied on 401 error', async () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockServersGet.mockRejectedValue({ response: { status: 401 } });

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('access-denied')).toBeInTheDocument();
    });
    consoleSpy.mockRestore();
  });

  it('shows 404 page on not found', async () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockServersGet.mockRejectedValue({ response: { status: 404 } });

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByText('404 - Planète introuvable')).toBeInTheDocument();
    });
    consoleSpy.mockRestore();
  });

  it('redirects to home on other errors', async () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockServersGet.mockRejectedValue({ response: { status: 500 } });

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(mockPush).toHaveBeenCalledWith('/home');
    });
    consoleSpy.mockRestore();
  });

  it('renders children after successful load', async () => {
    mockServersGet.mockResolvedValue({ id: 's1', name: 'Test Server' });
    mockChannelsList.mockResolvedValue([]);
    mockMembersList.mockResolvedValue([{ user_id: 'u1', role: 0 }]);

    render(<ServerLayout><div data-testid="child">child content</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('child')).toBeInTheDocument();
    });
  });

  it('handles null channels data', async () => {
    mockServersGet.mockResolvedValue({ id: 's1', name: 'Test Server' });
    mockChannelsList.mockResolvedValue(null);
    mockMembersList.mockResolvedValue([]);

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('server-sidebar')).toBeInTheDocument();
    });
  });

  it('handles null members data', async () => {
    mockServersGet.mockResolvedValue({ id: 's1', name: 'Test Server' });
    mockChannelsList.mockResolvedValue([]);
    mockMembersList.mockResolvedValue(null);

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('server-sidebar')).toBeInTheDocument();
    });
  });

  it('extracts activeChannelId from pathname', async () => {
    mockPathname = '/server/s1/c1';
    mockServersGet.mockResolvedValue({ id: 's1', name: 'Test Server' });
    mockChannelsList.mockResolvedValue([{ id: 'c1', name: 'general' }]);
    mockMembersList.mockResolvedValue([{ user_id: 'u1', role: 0 }]);

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByTestId('server-sidebar')).toBeInTheDocument();
    });
  });

  it('handles 404 retour button click', async () => {
    const consoleSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockServersGet.mockRejectedValue({ response: { status: 404 } });

    render(<ServerLayout><div>child</div></ServerLayout>);

    await waitFor(() => {
      expect(screen.getByText('Retour')).toBeInTheDocument();
    });

    screen.getByText('Retour').click();
    expect(mockPush).toHaveBeenCalledWith('/home');
    consoleSpy.mockRestore();
  });
});
