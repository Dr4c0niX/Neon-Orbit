import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import Planet from './Planet';

vi.mock('next/image', () => ({
  default: (props) => <img {...props} />
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, onClick, style, ...props }) => <div className={className} onClick={onClick} style={style}>{children}</div>,
  },
  AnimatePresence: ({ children }) => <>{children}</>,
}));

vi.mock('@/services/imageUtils', () => ({
  getImageUrl: (path) => path || '/default.png'
}));

const server = { id: 's1', name: 'TestPlanet', icon_url: '/planet.png', angle: 90 };

describe('Planet', () => {
  it('renders server image', () => {
    render(<Planet server={server} radius={200} orbitDuration={60} isActive={false} onSelect={() => {}} diameter={48} />);
    expect(screen.getByAltText('TestPlanet')).toBeInTheDocument();
  });

  it('shows name when active', () => {
    render(<Planet server={server} radius={200} orbitDuration={60} isActive={true} onSelect={() => {}} diameter={60} />);
    expect(screen.getByText('TestPlanet')).toBeInTheDocument();
  });

  it('hides name when not active', () => {
    render(<Planet server={server} radius={200} orbitDuration={60} isActive={false} onSelect={() => {}} diameter={48} />);
    expect(screen.queryByText('TestPlanet')).not.toBeInTheDocument();
  });

  it('calls onSelect when clicked', () => {
    const onSelect = vi.fn();
    render(<Planet server={server} radius={200} orbitDuration={60} isActive={false} onSelect={onSelect} diameter={48} />);
    // The outer motion.div has onClick that stops propagation and calls onSelect
    const img = screen.getByAltText('TestPlanet');
    // Click on the closest clickable parent
    const clickable = img.closest('[class*="cursor-pointer"]');
    if (clickable) fireEvent.click(clickable);
    expect(onSelect).toHaveBeenCalled();
  });

  it('renders with default icon', () => {
    const s = { id: 's2', name: 'NoIcon', angle: 0 };
    render(<Planet server={s} radius={100} orbitDuration={60} isActive={false} onSelect={() => {}} diameter={48} />);
    expect(screen.getByAltText('NoIcon')).toBeInTheDocument();
  });
});
