import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import MessageItem from './MessageItem';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

const baseMessage = {
  id: 'msg-1',
  content: 'Hello World',
  username: 'TestUser',
  user_id: 'user-1',
  created_at: new Date().toISOString(),
  updated_at: null,
  attachment_urls: [],
};

const author = {
  user_id: 'user-1',
  username: 'TestUser',
  avatar_url: '/chat-assets/user_avatar/test.png',
};

describe('MessageItem', () => {
  it('renders message content', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByText('Hello World')).toBeInTheDocument();
  });

  it('renders username', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByText('TestUser')).toBeInTheDocument();
  });

  it('shows edited tag when message is updated', () => {
    const editedMsg = { ...baseMessage, updated_at: new Date().toISOString() };
    render(<MessageItem message={editedMsg} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByText('(modifié)')).toBeInTheDocument();
  });

  it('does not show edited tag when not updated', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.queryByText('(modifié)')).not.toBeInTheDocument();
  });

  it('shows delete button for own messages', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByTitle('Supprimer')).toBeInTheDocument();
  });

  it('shows delete button for admin on others messages', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-2" userRole={1} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByTitle('Supprimer')).toBeInTheDocument();
  });

  it('shows edit button only for own messages', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByTitle('Modifier')).toBeInTheDocument();
  });

  it('does not show edit button for others messages', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.queryByTitle('Modifier')).not.toBeInTheDocument();
  });

  it('calls onDelete when delete clicked', () => {
    const onDelete = vi.fn();
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={onDelete} onEdit={() => {}} author={author} />);
    fireEvent.click(screen.getByTitle('Supprimer'));
    expect(onDelete).toHaveBeenCalledWith('msg-1');
  });

  it('enters edit mode on edit click', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    fireEvent.click(screen.getByTitle('Modifier'));
    expect(screen.getByText('Entrée pour sauvegarder')).toBeInTheDocument();
  });

  it('submits edit on form submit', () => {
    const onEdit = vi.fn();
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={() => {}} onEdit={onEdit} author={author} />);
    fireEvent.click(screen.getByTitle('Modifier'));
    const input = screen.getByDisplayValue('Hello World');
    fireEvent.change(input, { target: { value: 'Updated message' } });
    fireEvent.submit(input.closest('form'));
    expect(onEdit).toHaveBeenCalledWith('msg-1', 'Updated message');
  });

  it('cancels edit on Escape', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    fireEvent.click(screen.getByTitle('Modifier'));
    const input = screen.getByDisplayValue('Hello World');
    fireEvent.keyDown(input, { key: 'Escape' });
    expect(screen.getByText('Hello World')).toBeInTheDocument();
    expect(screen.queryByText('Entrée pour sauvegarder')).not.toBeInTheDocument();
  });

  it('renders attachment images', () => {
    const msgWithAttachments = { ...baseMessage, attachment_urls: ['/chat-assets/files/img.png'] };
    render(<MessageItem message={msgWithAttachments} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    expect(screen.getByAltText('Pièce jointe')).toBeInTheDocument();
  });

  it('formats time for today', () => {
    render(<MessageItem message={baseMessage} currentUserId="user-2" userRole={0} onDelete={() => {}} onEdit={() => {}} author={author} />);
    const timeEl = screen.getByText(/Aujourd'hui/);
    expect(timeEl).toBeInTheDocument();
  });

  it('does not submit empty edit', () => {
    const onEdit = vi.fn();
    render(<MessageItem message={baseMessage} currentUserId="user-1" userRole={0} onDelete={() => {}} onEdit={onEdit} author={author} />);
    fireEvent.click(screen.getByTitle('Modifier'));
    const input = screen.getByDisplayValue('Hello World');
    fireEvent.change(input, { target: { value: '   ' } });
    fireEvent.submit(input.closest('form'));
    expect(onEdit).not.toHaveBeenCalled();
  });
});
