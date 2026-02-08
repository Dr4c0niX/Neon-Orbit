import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/react';
import SpaceParticles from './SpaceParticles';

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, style, ...props }) => <div className={className} style={style}>{children}</div>,
  },
}));

describe('SpaceParticles', () => {
  it('renders container div', () => {
    const { container } = render(<SpaceParticles />);
    expect(container.firstChild).toBeInTheDocument();
    expect(container.firstChild.className).toContain('pointer-events-none');
  });

  it('renders particle elements after mount', async () => {
    const { container } = render(<SpaceParticles />);
    // useEffect generates particles on mount
    // With the mock, particles are rendered as divs
    const particleDivs = container.querySelectorAll('.rounded-full');
    expect(particleDivs.length).toBeGreaterThan(0);
  });
});
