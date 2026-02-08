import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import ServerCard from './ServerCard';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, onClick, ...props }) => <div className={className} onClick={onClick}>{children}</div>,
  },
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

const server = { id: 's1', name: 'TestServer', icon_url: '/test.png' };

describe('ServerCard', () => {
  it('renders server name', () => {
    render(<ServerCard server={server} index={0} />);
    expect(screen.getByText('TestServer')).toBeInTheDocument();
  });

  it('renders link to server', () => {
    render(<ServerCard server={server} index={0} />);
    expect(document.querySelector('a[href="/server/s1"]')).toBeInTheDocument();
  });

  it('renders server icon', () => {
    render(<ServerCard server={server} index={0} />);
    expect(screen.getByAltText('TestServer')).toBeInTheDocument();
  });

  it('renders "Cliquez pour entrer" text', () => {
    render(<ServerCard server={server} index={0} />);
    expect(screen.getByText('Cliquez pour entrer')).toBeInTheDocument();
  });

  it('renders with default icon when no icon_url', () => {
    render(<ServerCard server={{ id: 's2', name: 'NoIcon' }} index={0} />);
    expect(screen.getByText('NoIcon')).toBeInTheDocument();
  });
});
