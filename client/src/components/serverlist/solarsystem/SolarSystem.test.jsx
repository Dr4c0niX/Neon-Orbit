import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import SolarSystem from './SolarSystem';

vi.mock('./SpaceParticles', () => ({
  default: () => <div data-testid="space-particles">Particles</div>
}));

vi.mock('./SunCore', () => ({
  default: ({ activeServer }) => <div data-testid="sun-core">{activeServer?.name}</div>
}));

vi.mock('./OrbitRing', () => ({
  default: ({ orbit, activeServerId, onSelect }) => (
    <div data-testid="orbit-ring">
      {orbit.servers.map(s => (
        <button key={s.id} data-testid={`planet-${s.id}`} onClick={() => onSelect(s.id)}>{s.name}</button>
      ))}
    </div>
  )
}));

const servers = [
  { id: 's1', name: 'Server1' },
  { id: 's2', name: 'Server2' },
  { id: 's3', name: 'Server3' },
];

describe('SolarSystem', () => {
  it('renders space particles', () => {
    render(<SolarSystem servers={servers} />);
    expect(screen.getByTestId('space-particles')).toBeInTheDocument();
  });

  it('renders sun core with first server active', () => {
    render(<SolarSystem servers={servers} />);
    expect(screen.getByTestId('sun-core')).toHaveTextContent('Server1');
  });

  it('renders orbit rings', () => {
    render(<SolarSystem servers={servers} />);
    expect(screen.getAllByTestId('orbit-ring').length).toBeGreaterThan(0);
  });

  it('renders all server names', () => {
    render(<SolarSystem servers={servers} />);
    expect(screen.getAllByText('Server1').length).toBeGreaterThan(0);
    expect(screen.getByText('Server2')).toBeInTheDocument();
    expect(screen.getByText('Server3')).toBeInTheDocument();
  });

  it('handles single server', () => {
    render(<SolarSystem servers={[{ id: 's1', name: 'Only' }]} />);
    expect(screen.getByTestId('sun-core')).toHaveTextContent('Only');
  });

  it('distributes servers across orbits', () => {
    const manyServers = Array.from({ length: 10 }, (_, i) => ({ id: `s${i}`, name: `Server${i}` }));
    render(<SolarSystem servers={manyServers} />);
    // Should have multiple orbit rings
    expect(screen.getAllByTestId('orbit-ring').length).toBeGreaterThanOrEqual(2);
  });
});
