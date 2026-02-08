import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import ServerList from './ServerList';

vi.mock('./ServerCard', () => ({
  default: ({ server, index }) => <div data-testid={`server-card-${server.id}`}>{server.name}</div>
}));

const servers = [
  { id: 's1', name: 'Server1' },
  { id: 's2', name: 'Server2' },
  { id: 's3', name: 'Server3' },
];

describe('ServerList', () => {
  it('renders server count', () => {
    render(<ServerList servers={servers} />);
    expect(screen.getByText(/Vos Serveurs \(3\)/)).toBeInTheDocument();
  });

  it('renders all server cards', () => {
    render(<ServerList servers={servers} />);
    expect(screen.getByTestId('server-card-s1')).toBeInTheDocument();
    expect(screen.getByTestId('server-card-s2')).toBeInTheDocument();
    expect(screen.getByTestId('server-card-s3')).toBeInTheDocument();
  });

  it('renders server names', () => {
    render(<ServerList servers={servers} />);
    expect(screen.getByText('Server1')).toBeInTheDocument();
    expect(screen.getByText('Server2')).toBeInTheDocument();
  });

  it('renders empty list', () => {
    render(<ServerList servers={[]} />);
    expect(screen.getByText(/Vos Serveurs \(0\)/)).toBeInTheDocument();
  });
});
