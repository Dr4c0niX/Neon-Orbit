import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import ServerEditForm from './ServerEditForm';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

vi.mock('@/services/api', () => ({
  serversApi: {
    update: vi.fn().mockResolvedValue({}),
  },
}));

const server = { id: 's1', name: 'TestServer', icon_url: '/chat-assets/test.png' };

describe('ServerEditForm', () => {
  it('renders server name input', () => {
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    expect(screen.getByDisplayValue('TestServer')).toBeInTheDocument();
  });

  it('shows read-only warning for non-owner', () => {
    render(<ServerEditForm server={server} isOwner={false} onUpdate={() => {}} />);
    expect(screen.getByText('Lecture seule')).toBeInTheDocument();
  });

  it('disables input for non-owner', () => {
    render(<ServerEditForm server={server} isOwner={false} onUpdate={() => {}} />);
    expect(screen.getByDisplayValue('TestServer')).toBeDisabled();
  });

  it('shows save button for owner', () => {
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    expect(screen.getByText('Sauvegarder')).toBeInTheDocument();
  });

  it('hides save button for non-owner', () => {
    render(<ServerEditForm server={server} isOwner={false} onUpdate={() => {}} />);
    expect(screen.queryByText('Sauvegarder')).not.toBeInTheDocument();
  });

  it('disables save when no changes', () => {
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    expect(screen.getByText('Sauvegarder')).toBeDisabled();
  });

  it('enables save when name changed', () => {
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    fireEvent.change(screen.getByDisplayValue('TestServer'), { target: { value: 'NewName' } });
    expect(screen.getByText('Sauvegarder')).not.toBeDisabled();
  });

  it('submits updates', async () => {
    const { serversApi } = await import('@/services/api');
    const onUpdate = vi.fn();
    render(<ServerEditForm server={server} isOwner={true} onUpdate={onUpdate} />);
    fireEvent.change(screen.getByDisplayValue('TestServer'), { target: { value: 'NewName' } });
    fireEvent.click(screen.getByText('Sauvegarder'));

    await waitFor(() => {
      expect(screen.getByText('Serveur mis à jour avec succès!')).toBeInTheDocument();
    });
  });

  it('shows error on failed update', async () => {
    const { serversApi } = await import('@/services/api');
    serversApi.update.mockRejectedValueOnce({ response: { data: { error: 'Error' } } });
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    fireEvent.change(screen.getByDisplayValue('TestServer'), { target: { value: 'NewName' } });
    fireEvent.click(screen.getByText('Sauvegarder'));

    await waitFor(() => {
      expect(screen.getByText('Error')).toBeInTheDocument();
    });
  });

  it('renders icon label', () => {
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    expect(screen.getByText('Icône du serveur')).toBeInTheDocument();
  });

  it('renders format info', () => {
    render(<ServerEditForm server={server} isOwner={true} onUpdate={() => {}} />);
    expect(screen.getByText('Formats supportés: JPG, PNG, WEBP, GIF')).toBeInTheDocument();
  });
});
