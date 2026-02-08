import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import TypingIndicator from './TypingIndicator';

describe('TypingIndicator', () => {
  it('returns null when no users', () => {
    const { container } = render(<TypingIndicator users={[]} />);
    expect(container.firstChild).toBeNull();
  });

  it('returns null when users is null', () => {
    const { container } = render(<TypingIndicator users={null} />);
    expect(container.firstChild).toBeNull();
  });

  it('shows single user typing', () => {
    render(<TypingIndicator users={[{ username: 'Alice' }]} />);
    expect(screen.getByText("Alice est en train d'écrire")).toBeInTheDocument();
  });

  it('shows two users typing', () => {
    render(<TypingIndicator users={[{ username: 'Alice' }, { username: 'Bob' }]} />);
    expect(screen.getByText("Alice et Bob sont en train d'écrire")).toBeInTheDocument();
  });

  it('shows multiple users typing', () => {
    render(<TypingIndicator users={[{ username: 'Alice' }, { username: 'Bob' }, { username: 'Charlie' }]} />);
    expect(screen.getByText("Alice et 2 autres sont en train d'écrire")).toBeInTheDocument();
  });

  it('renders bouncing dots', () => {
    const { container } = render(<TypingIndicator users={[{ username: 'Alice' }]} />);
    const dots = container.querySelectorAll('.animate-bounce');
    expect(dots.length).toBe(3);
  });
});
