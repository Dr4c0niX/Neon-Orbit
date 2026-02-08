import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import OrbitRing from './OrbitRing';

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, style, ...props }) => <div className={className} style={style}>{children}</div>,
  },
}));

vi.mock('./Planet', () => ({
  default: ({ server, isActive }) => <div data-testid={`planet-${server.id}`}>{server.name}{isActive ? ' (active)' : ''}</div>
}));

const orbit = {
  radius: 200,
  servers: [
    { id: 's1', name: 'Server1', angle: 0 },
    { id: 's2', name: 'Server2', angle: 180 },
  ],
};

describe('OrbitRing', () => {
  it('renders all planets in orbit', () => {
    render(<OrbitRing orbit={orbit} orbitDuration={60} activeServerId="s1" onSelect={() => {}} />);
    expect(screen.getByTestId('planet-s1')).toBeInTheDocument();
    expect(screen.getByTestId('planet-s2')).toBeInTheDocument();
  });

  it('passes active state to correct planet', () => {
    render(<OrbitRing orbit={orbit} orbitDuration={60} activeServerId="s1" onSelect={() => {}} />);
    expect(screen.getByTestId('planet-s1')).toHaveTextContent('(active)');
    expect(screen.getByTestId('planet-s2')).not.toHaveTextContent('(active)');
  });

  it('renders server names', () => {
    render(<OrbitRing orbit={orbit} orbitDuration={60} activeServerId={null} onSelect={() => {}} />);
    expect(screen.getByText('Server1')).toBeInTheDocument();
    expect(screen.getByText('Server2')).toBeInTheDocument();
  });
});
