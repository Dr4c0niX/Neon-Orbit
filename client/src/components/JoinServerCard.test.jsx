import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import JoinServerCard from './JoinServerCard';

const mockPush = vi.fn();
const mockReconnect = vi.fn();

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: mockPush }),
}));

vi.mock('@/context/WebSocketContext', () => ({
  useWebSocket: () => ({ reconnect: mockReconnect }),
}));

vi.mock('@/services/api', () => ({
  linksApi: {
    joinWithCode: vi.fn(),
  },
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, ...props }) => <div>{children}</div>,
    p: ({ children, ...props }) => <p>{children}</p>,
  },
}));

vi.mock('@/components/Input', () => ({
  default: ({ value, onChange, placeholder, ...props }) => (
    <input value={value} onChange={onChange} placeholder={placeholder} {...props} />
  ),
}));

vi.mock('@/components/Button', () => ({
  default: ({ children, ...props }) => <button {...props}>{children}</button>,
}));

describe('JoinServerCard', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders join server title', () => {
    render(<JoinServerCard />);
    expect(screen.getByText('Rejoindre une Planète')).toBeInTheDocument();
  });

  it('renders input field', () => {
    render(<JoinServerCard />);
    expect(screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)")).toBeInTheDocument();
  });

  it('renders join button', () => {
    render(<JoinServerCard />);
    expect(screen.getByText('Rejoindre')).toBeInTheDocument();
  });

  it('converts input to uppercase', () => {
    render(<JoinServerCard />);
    const input = screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)");
    fireEvent.change(input, { target: { value: 'abc123' } });
    expect(input.value).toBe('ABC123');
  });

  it('shows error for empty code submission', async () => {
    render(<JoinServerCard />);
    const input = screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)");
    fireEvent.change(input, { target: { value: 'ABC' } });
    // Clear it
    fireEvent.change(input, { target: { value: '' } });
    fireEvent.submit(input.closest('form'));
    await waitFor(() => {
      expect(screen.getByText("Veuillez entrer un code d'invitation")).toBeInTheDocument();
    });
  });

  it('joins server successfully', async () => {
    const { linksApi } = await import('@/services/api');
    linksApi.joinWithCode.mockResolvedValue({ server_id: 's1' });

    render(<JoinServerCard />);
    const input = screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)");
    fireEvent.change(input, { target: { value: 'VALID1' } });
    fireEvent.submit(input.closest('form'));

    await waitFor(() => {
      expect(screen.getByText('Vous avez rejoint le serveur !')).toBeInTheDocument();
    });
  });

  it('shows error for invalid code (404)', async () => {
    const { linksApi } = await import('@/services/api');
    linksApi.joinWithCode.mockRejectedValue({ response: { status: 404 } });

    render(<JoinServerCard />);
    const input = screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)");
    fireEvent.change(input, { target: { value: 'INVALID' } });
    fireEvent.submit(input.closest('form'));

    await waitFor(() => {
      expect(screen.getByText("Code d'invitation invalide ou expiré")).toBeInTheDocument();
    });
  });

  it('shows error for already member (409)', async () => {
    const { linksApi } = await import('@/services/api');
    linksApi.joinWithCode.mockRejectedValue({ response: { status: 409 } });

    render(<JoinServerCard />);
    const input = screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)");
    fireEvent.change(input, { target: { value: 'VALID1' } });
    fireEvent.submit(input.closest('form'));

    await waitFor(() => {
      expect(screen.getByText('Vous êtes déjà membre de ce serveur')).toBeInTheDocument();
    });
  });

  it('shows generic error for other failures', async () => {
    const { linksApi } = await import('@/services/api');
    linksApi.joinWithCode.mockRejectedValue({ response: { status: 500 } });

    render(<JoinServerCard />);
    const input = screen.getByPlaceholderText("Code d'invitation (ex: A3F7K2P9)");
    fireEvent.change(input, { target: { value: 'VALID1' } });
    fireEvent.submit(input.closest('form'));

    await waitFor(() => {
      expect(screen.getByText('Une erreur est survenue')).toBeInTheDocument();
    });
  });
});
