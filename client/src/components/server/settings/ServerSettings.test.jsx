import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import ServerSettings from './ServerSettings';

vi.mock('framer-motion', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

vi.mock('./ServerEditForm', () => ({
  default: () => <div data-testid="server-edit-form">ServerEditForm</div>
}));

vi.mock('./MemberManagement', () => ({
  default: () => <div data-testid="member-management">MemberManagement</div>
}));

vi.mock('./InviteManagement', () => ({
  default: () => <div data-testid="invite-management">InviteManagement</div>
}));

vi.mock('./LeaveServerManagement', () => ({
  default: () => <div data-testid="leave-management">LeaveServerManagement</div>
}));

const baseProps = {
  server: { id: 's1', name: 'TestServer' },
  userRole: 2,
  serverId: 's1',
  members: [],
  currentUserId: 'u1',
  onServerUpdate: vi.fn(),
  onMembersUpdate: vi.fn(),
  onClose: vi.fn(),
};

describe('ServerSettings', () => {
  it('renders Paramètres heading', () => {
    render(<ServerSettings {...baseProps} />);
    expect(screen.getByText('Paramètres')).toBeInTheDocument();
  });

  it('renders server name at bottom', () => {
    render(<ServerSettings {...baseProps} />);
    expect(screen.getByText('TestServer')).toBeInTheDocument();
  });

  it('renders General tab by default', () => {
    render(<ServerSettings {...baseProps} />);
    expect(screen.getByTestId('server-edit-form')).toBeInTheDocument();
  });

  it('shows all tabs for owner', () => {
    render(<ServerSettings {...baseProps} />);
    expect(screen.getAllByText('Général').length).toBeGreaterThan(0);
    expect(screen.getByText('Invitations')).toBeInTheDocument();
    expect(screen.getByText('Membres')).toBeInTheDocument();
    expect(screen.getByText('Zone Danger')).toBeInTheDocument();
  });

  it('hides Members tab for non-owner', () => {
    render(<ServerSettings {...baseProps} userRole={1} />);
    expect(screen.queryByText('Membres')).not.toBeInTheDocument();
  });

  it('hides Invitations tab for regular member', () => {
    render(<ServerSettings {...baseProps} userRole={0} />);
    expect(screen.queryByText('Invitations')).not.toBeInTheDocument();
  });

  it('switches to danger tab', () => {
    render(<ServerSettings {...baseProps} />);
    fireEvent.click(screen.getByText('Zone Danger'));
    expect(screen.getByTestId('leave-management')).toBeInTheDocument();
  });

  it('switches to invites tab', () => {
    render(<ServerSettings {...baseProps} />);
    fireEvent.click(screen.getByText('Invitations'));
    expect(screen.getByTestId('invite-management')).toBeInTheDocument();
  });

  it('switches to members tab', () => {
    render(<ServerSettings {...baseProps} />);
    fireEvent.click(screen.getByText('Membres'));
    expect(screen.getByTestId('member-management')).toBeInTheDocument();
  });

  it('renders close button', () => {
    render(<ServerSettings {...baseProps} />);
    const closeButtons = screen.getAllByRole('button');
    expect(closeButtons.length).toBeGreaterThan(0);
  });
});
