import { describe, it, expect, vi } from 'vitest'; 
import React from 'react';
import { render, screen, fireEvent } from '@testing-library/react';
import Button from '../Button'; 

describe('Button Component', () => {
  it('renders children correctly', () => {
    const buttonText = 'Launch Mission';
    render(<Button>{buttonText}</Button>);
    
    const buttonElement = screen.getByRole('button', { name: buttonText });
    expect(buttonElement).toBeInTheDocument();
  });

  it('calls the onClick handler when clicked', () => {
    const handleClick = vi.fn(); // Remplacé jest.fn() par vi.fn() pour Vitest
    render(<Button onClick={handleClick}>Click Me</Button>);
    
    const buttonElement = screen.getByRole('button');
    fireEvent.click(buttonElement);
    
    expect(handleClick).toHaveBeenCalledTimes(1);
  });

  it('applies primary variant classes by default', () => {
    render(<Button>Primary Button</Button>);
    
    const buttonElement = screen.getByRole('button');
    expect(buttonElement).toHaveClass('bg-cyan-500/10');
    expect(buttonElement).toHaveClass('border-cyan-500/50');
  });

  it('applies secondary variant classes when specified', () => {
    render(<Button variant="secondary">Secondary Button</Button>);
    
    const buttonElement = screen.getByRole('button');
    expect(buttonElement).toHaveClass('bg-white/5');
    expect(buttonElement).toHaveClass('backdrop-blur-md');
  });

  it('sets the correct type attribute', () => {
    render(<Button type="submit">Submit</Button>);
    
    const buttonElement = screen.getByRole('button');
    expect(buttonElement).toHaveAttribute('type', 'submit');
  });
});