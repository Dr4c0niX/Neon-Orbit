import { describe, it, expect, vi } from 'vitest'; // Import explicite depuis vitest
import React from 'react';
import { render, screen, fireEvent } from '@testing-library/react';
import Button from './Button'; // Assurez-vous que le chemin est correct

describe('Button Component', () => {
  // Test 1: Verifies the button renders with the correct text
  it('renders children correctly', () => {
    const buttonText = 'Launch Mission';
    render(<Button>{buttonText}</Button>);
    
    const buttonElement = screen.getByRole('button', { name: buttonText });
    expect(buttonElement).toBeInTheDocument();
  });

  // Test 2: Verifies the onClick handler works
  it('calls the onClick handler when clicked', () => {
    const handleClick = vi.fn(); // Remplacé jest.fn() par vi.fn() pour Vitest
    render(<Button onClick={handleClick}>Click Me</Button>);
    
    const buttonElement = screen.getByRole('button');
    fireEvent.click(buttonElement);
    
    expect(handleClick).toHaveBeenCalledTimes(1);
  });

  // Test 3: Verifies the Primary variant styles (default)
  it('applies primary variant classes by default', () => {
    render(<Button>Primary Button</Button>);
    
    const buttonElement = screen.getByRole('button');
    expect(buttonElement).toHaveClass('bg-cyan-500/10');
    expect(buttonElement).toHaveClass('border-cyan-500/50');
  });

  // Test 4: Verifies the Secondary variant styles
  it('applies secondary variant classes when specified', () => {
    render(<Button variant="secondary">Secondary Button</Button>);
    
    const buttonElement = screen.getByRole('button');
    expect(buttonElement).toHaveClass('bg-white/5');
    expect(buttonElement).toHaveClass('backdrop-blur-md');
  });

  // Test 5: Verifies the button type attribute
  it('sets the correct type attribute', () => {
    render(<Button type="submit">Submit</Button>);
    
    const buttonElement = screen.getByRole('button');
    expect(buttonElement).toHaveAttribute('type', 'submit');
  });
});