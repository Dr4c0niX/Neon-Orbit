import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import MessageInput from './MessageInput';

vi.mock('emoji-picker-react', () => ({
  default: () => <div data-testid="emoji-picker">Emoji Picker</div>,
  Theme: { DARK: 'dark' },
}));

describe('MessageInput', () => {
  const defaultProps = {
    onSend: vi.fn(),
    onStartTyping: vi.fn(),
    onStopTyping: vi.fn(),
    channelName: 'general',
  };

  it('renders input with channel placeholder', () => {
    render(<MessageInput {...defaultProps} />);
    expect(screen.getByPlaceholderText('Envoyer un message dans #general')).toBeInTheDocument();
  });

  it('renders fallback placeholder when no channel name', () => {
    render(<MessageInput {...defaultProps} channelName={undefined} />);
    expect(screen.getByPlaceholderText('Envoyer un message dans #...')).toBeInTheDocument();
  });

  it('sends message on form submit', () => {
    const onSend = vi.fn();
    render(<MessageInput {...defaultProps} onSend={onSend} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.change(input, { target: { value: 'Hello' } });
    fireEvent.submit(input.closest('form'));
    expect(onSend).toHaveBeenCalledWith('Hello');
  });

  it('does not send empty message', () => {
    const onSend = vi.fn();
    render(<MessageInput {...defaultProps} onSend={onSend} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.submit(input.closest('form'));
    expect(onSend).not.toHaveBeenCalled();
  });

  it('sends message on Enter key', () => {
    const onSend = vi.fn();
    render(<MessageInput {...defaultProps} onSend={onSend} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.change(input, { target: { value: 'Hello' } });
    fireEvent.keyDown(input, { key: 'Enter', shiftKey: false });
    expect(onSend).toHaveBeenCalledWith('Hello');
  });

  it('does not send on Shift+Enter', () => {
    const onSend = vi.fn();
    render(<MessageInput {...defaultProps} onSend={onSend} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.change(input, { target: { value: 'Hello' } });
    fireEvent.keyDown(input, { key: 'Enter', shiftKey: true });
    expect(onSend).not.toHaveBeenCalled();
  });

  it('calls onStartTyping when typing', () => {
    const onStartTyping = vi.fn();
    render(<MessageInput {...defaultProps} onStartTyping={onStartTyping} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.change(input, { target: { value: 'H' } });
    expect(onStartTyping).toHaveBeenCalled();
  });

  it('clears input after sending', () => {
    render(<MessageInput {...defaultProps} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.change(input, { target: { value: 'Hello' } });
    fireEvent.submit(input.closest('form'));
    expect(input.value).toBe('');
  });

  it('disables submit button when empty', () => {
    render(<MessageInput {...defaultProps} />);
    const submitBtn = document.querySelector('button[type="submit"]');
    expect(submitBtn).toBeDisabled();
  });

  it('calls onStopTyping when sending a message while typing', () => {
    const onStopTyping = vi.fn();
    const onStartTyping = vi.fn();
    render(<MessageInput {...defaultProps} onStartTyping={onStartTyping} onStopTyping={onStopTyping} />);
    const input = screen.getByPlaceholderText('Envoyer un message dans #general');
    fireEvent.change(input, { target: { value: 'Hello' } });
    fireEvent.submit(input.closest('form'));
    expect(onStopTyping).toHaveBeenCalled();
  });
});
