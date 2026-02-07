import { describe, it, expect, vi } from 'vitest';
import React from 'react';
import { render, screen } from '@testing-library/react';
import PublicLayout from './layout';

vi.mock('@/components/Hyperspeed', () => ({
  default: () => <div data-testid="hyperspeed-mock">Hyperspeed</div>
}));

describe('PublicLayout', () => {
  it('renders children', () => {
    render(
      <PublicLayout>
        <div data-testid="child">Child Content</div>
      </PublicLayout>
    );
    expect(screen.getByTestId('child')).toHaveTextContent('Child Content');
  });

  it('renders Hyperspeed component', () => {
    render(
      <PublicLayout>
        <div>Test</div>
      </PublicLayout>
    );
    expect(screen.getByTestId('hyperspeed-mock')).toBeInTheDocument();
  });

  it('renders fixed background container', () => {
    render(
      <PublicLayout>
        <div>Test</div>
      </PublicLayout>
    );
    expect(document.querySelector('.fixed')).toBeInTheDocument();
  });

  it('renders children container with relative positioning', () => {
    render(
      <PublicLayout>
        <div>Test</div>
      </PublicLayout>
    );
    expect(document.querySelector('.relative')).toBeInTheDocument();
  });

  it('applies z-0 to background container', () => {
    render(
      <PublicLayout>
        <div>Test</div>
      </PublicLayout>
    );
    expect(document.querySelector('.z-0')).toBeInTheDocument();
  });

  it('applies z-10 to content container', () => {
    render(
      <PublicLayout>
        <div>Test</div>
      </PublicLayout>
    );
    expect(document.querySelector('.z-10')).toBeInTheDocument();
  });

  it('renders multiple children', () => {
    render(
      <PublicLayout>
        <div data-testid="child1">Child 1</div>
        <div data-testid="child2">Child 2</div>
      </PublicLayout>
    );
    expect(screen.getByTestId('child1')).toBeInTheDocument();
    expect(screen.getByTestId('child2')).toBeInTheDocument();
  });
});
