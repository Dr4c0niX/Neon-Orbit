import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import SunCore from './SunCore';

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

vi.mock('motion/react', () => ({
  motion: {
    button: ({ children, ...props }) => <button>{children}</button>,
  },
}));

describe('SunCore', () => {
  it('returns null when no active server', () => {
    const { container } = render(<SunCore activeServer={null} />);
    expect(container.firstChild).toBeNull();
  });

  it('renders server name', () => {
    render(<SunCore activeServer={{ id: 's1', name: 'TestServer' }} />);
    expect(screen.getByText('TestServer')).toBeInTheDocument();
  });

  it('renders "Entrer sur" text', () => {
    render(<SunCore activeServer={{ id: 's1', name: 'TestServer' }} />);
    expect(screen.getByText('Entrer sur')).toBeInTheDocument();
  });

  it('renders link to server', () => {
    render(<SunCore activeServer={{ id: 's1', name: 'TestServer' }} />);
    expect(document.querySelector('a[href="/server/s1"]')).toBeInTheDocument();
  });
});
