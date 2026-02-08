import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import LeaveServerManagement from './LeaveServerManagement';

const mockPush = vi.fn();

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: mockPush }),
}));

vi.mock('@/services/api', () => ({
  membersApi: {
    leave: vi.fn().mockResolvedValue({}),
  },
  serversApi: {
    delete: vi.fn().mockResolvedValue({}),
  },
}));

describe('LeaveServerManagement', () => {
  it('shows leave section for non-owner', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={false} onClose={() => {}} />);
    expect(screen.getAllByText(/Quitter le serveur/).length).toBeGreaterThan(0);
  });

  it('shows leave description for non-owner', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={false} onClose={() => {}} />);
    expect(screen.getByText(/Vous ne pourrez plus accéder/)).toBeInTheDocument();
  });

  it('shows delete section for owner', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    expect(screen.getAllByText(/Supprimer le serveur/).length).toBeGreaterThan(0);
  });

  it('shows transfer tip for owner', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    expect(screen.getByText(/transférez d'abord la propriété/)).toBeInTheDocument();
  });

  it('does not show leave for owner', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    expect(screen.queryByText(/Quitter le serveur/)).not.toBeInTheDocument();
  });

  it('shows confirm delete form when delete button clicked', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    // Click the button (not the h3)
    const buttons = screen.getAllByRole('button');
    const deleteBtn = buttons.find(b => b.textContent.includes('Supprimer le serveur'));
    fireEvent.click(deleteBtn);
    expect(screen.getByPlaceholderText('TestServer')).toBeInTheDocument();
  });

  it('shows cancel button in delete confirm', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    const buttons = screen.getAllByRole('button');
    const deleteBtn = buttons.find(b => b.textContent.includes('Supprimer le serveur'));
    fireEvent.click(deleteBtn);
    expect(screen.getByText('Annuler')).toBeInTheDocument();
  });

  it('disables confirm when name does not match', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    const buttons = screen.getAllByRole('button');
    const deleteBtn = buttons.find(b => b.textContent.includes('Supprimer le serveur'));
    fireEvent.click(deleteBtn);
    expect(screen.getByText('Confirmer la suppression')).toBeDisabled();
  });

  it('enables confirm when name matches', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    const buttons = screen.getAllByRole('button');
    const deleteBtn = buttons.find(b => b.textContent.includes('Supprimer le serveur'));
    fireEvent.click(deleteBtn);
    fireEvent.change(screen.getByPlaceholderText('TestServer'), { target: { value: 'TestServer' } });
    expect(screen.getByText('Confirmer la suppression')).not.toBeDisabled();
  });

  it('cancels delete confirm', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    const buttons = screen.getAllByRole('button');
    const deleteBtn = buttons.find(b => b.textContent.includes('Supprimer le serveur'));
    fireEvent.click(deleteBtn);
    fireEvent.click(screen.getByText('Annuler'));
    expect(screen.queryByPlaceholderText('TestServer')).not.toBeInTheDocument();
  });

  it('warns about irreversibility', () => {
    render(<LeaveServerManagement serverId="s1" serverName="TestServer" isOwner={true} onClose={() => {}} />);
    expect(screen.getByText(/irréversible/)).toBeInTheDocument();
  });
});
