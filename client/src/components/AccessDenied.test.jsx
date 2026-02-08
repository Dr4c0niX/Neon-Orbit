import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import AccessDenied from './AccessDenied';

vi.mock('next/link', () => ({
  default: ({ children, href }) => <a href={href}>{children}</a>
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, ...props }) => <div {...Object.fromEntries(Object.entries(props).filter(([k]) => !['initial', 'animate', 'transition', 'whileHover', 'whileTap', 'exit'].includes(k)))}>{children}</div>,
    button: ({ children, ...props }) => <button {...Object.fromEntries(Object.entries(props).filter(([k]) => !['initial', 'animate', 'transition', 'whileHover', 'whileTap', 'exit'].includes(k)))}>{children}</button>,
  },
}));

describe('AccessDenied', () => {
  it('renders the denied message', () => {
    render(<AccessDenied />);
    expect(screen.getByText('ATTERISSAGE REFUSÉ')).toBeInTheDocument();
  });

  it('renders the description', () => {
    render(<AccessDenied />);
    expect(screen.getByText(/Accès à cette planète restreint/)).toBeInTheDocument();
  });

  it('renders return button', () => {
    render(<AccessDenied />);
    expect(screen.getByText('Retour au hub')).toBeInTheDocument();
  });

  it('has link to /home', () => {
    render(<AccessDenied />);
    const link = screen.getByText('Retour au hub').closest('a');
    expect(link).toHaveAttribute('href', '/home');
  });

  it('renders the canvas element for glitch effect', () => {
    const { container } = render(<AccessDenied />);
    expect(container.querySelector('canvas')).toBeInTheDocument();
  });

  it('renders the warning icon SVG', () => {
    const { container } = render(<AccessDenied />);
    const svgs = container.querySelectorAll('svg');
    expect(svgs.length).toBeGreaterThan(0);
  });
});
