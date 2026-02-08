import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import MemberItem from './MemberItem';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

const baseMember = {
  user_id: 'user-1',
  username: 'TestUser',
  avatar_url: '/chat-assets/user_avatar/test.png',
};

describe('MemberItem', () => {
  it('renders member username', () => {
    render(<MemberItem member={baseMember} currentUserId="user-2" online={true} onClick={() => {}} />);
    expect(screen.getByText('TestUser')).toBeInTheDocument();
  });

  it('renders default username when missing', () => {
    render(<MemberItem member={{ ...baseMember, username: null }} currentUserId="user-2" online={true} onClick={() => {}} />);
    expect(screen.getByText('Utilisateur')).toBeInTheDocument();
  });

  it('applies online green indicator', () => {
    const { container } = render(<MemberItem member={baseMember} currentUserId="user-2" online={true} onClick={() => {}} />);
    expect(container.querySelector('.bg-green-500')).toBeInTheDocument();
  });

  it('applies offline gray indicator', () => {
    const { container } = render(<MemberItem member={baseMember} currentUserId="user-2" online={false} onClick={() => {}} />);
    expect(container.querySelector('.bg-gray-500')).toBeInTheDocument();
  });

  it('applies grayscale when offline', () => {
    const { container } = render(<MemberItem member={baseMember} currentUserId="user-2" online={false} onClick={() => {}} />);
    expect(container.querySelector('.grayscale')).toBeInTheDocument();
  });

  it('highlights current user', () => {
    const { container } = render(<MemberItem member={baseMember} currentUserId="user-1" online={true} onClick={() => {}} />);
    expect(container.firstChild).toHaveClass('bg-white/5');
  });

  it('applies opacity when offline', () => {
    const { container } = render(<MemberItem member={baseMember} currentUserId="user-2" online={false} onClick={() => {}} />);
    expect(container.firstChild).toHaveClass('opacity-40');
  });

  it('calls onClick when clicked', () => {
    const onClick = vi.fn();
    render(<MemberItem member={baseMember} currentUserId="user-2" online={true} onClick={onClick} />);
    fireEvent.click(screen.getByText('TestUser').closest('div[class*="flex items-center"]'));
    expect(onClick).toHaveBeenCalled();
  });

  it('renders with role color', () => {
    render(<MemberItem member={baseMember} currentUserId="user-2" online={true} onClick={() => {}} roleColor="text-cyan-400" />);
    expect(screen.getByText('TestUser')).toHaveClass('text-cyan-400');
  });

  it('renders default avatar when avatar_url is null', () => {
    render(<MemberItem member={{ ...baseMember, avatar_url: null }} currentUserId="user-2" online={true} onClick={() => {}} />);
    const img = screen.getByAltText('TestUser');
    expect(img).toBeInTheDocument();
  });
});
