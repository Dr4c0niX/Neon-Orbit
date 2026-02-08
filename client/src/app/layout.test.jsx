import { describe, it, expect, vi } from 'vitest';
import React from 'react';
import { render, screen } from '@testing-library/react';
import RootLayout, { metadata } from './layout';

vi.mock('@/context/AuthContext', () => ({
  AuthProvider: ({ children }) => <div data-testid="auth-provider">{children}</div>
}));

vi.mock('@/context/WebSocketContext', () => ({
  WebSocketProvider: ({ children }) => <div data-testid="ws-provider">{children}</div>
}));

vi.mock('./globals.css', () => ({}));

describe('RootLayout', () => {
  it('renders children', () => {
    render(
      <RootLayout>
        <div data-testid="child">Child Content</div>
      </RootLayout>
    );
    expect(screen.getByTestId('child')).toHaveTextContent('Child Content');
  });

  it('wraps children with AuthProvider', () => {
    render(
      <RootLayout>
        <div data-testid="child">Test</div>
      </RootLayout>
    );
    expect(screen.getByTestId('auth-provider')).toBeInTheDocument();
  });

  it('wraps children with WebSocketProvider', () => {
    render(
      <RootLayout>
        <div>Test</div>
      </RootLayout>
    );
    expect(screen.getByTestId('ws-provider')).toBeInTheDocument();
  });

  it('renders html element with french locale', () => {
    render(
      <RootLayout>
        <div>Test</div>
      </RootLayout>
    );
    expect(document.querySelector('html')).toHaveAttribute('lang', 'fr-FR');
  });

  it('renders body with correct classes', () => {
    render(
      <RootLayout>
        <div>Test</div>
      </RootLayout>
    );
    const body = document.querySelector('body');
    expect(body).toHaveClass('antialiased');
  });

  it('renders container div', () => {
    render(
      <RootLayout>
        <div>Test</div>
      </RootLayout>
    );
    expect(document.querySelector('.w-screen')).toBeInTheDocument();
  });

  it('renders multiple children', () => {
    render(
      <RootLayout>
        <div data-testid="child1">Child 1</div>
        <div data-testid="child2">Child 2</div>
      </RootLayout>
    );
    expect(screen.getByTestId('child1')).toBeInTheDocument();
    expect(screen.getByTestId('child2')).toBeInTheDocument();
  });
});

describe('Metadata', () => {
  it('has correct title', () => {
    expect(metadata.title).toBe('Neon Orbit');
  });

  it('has correct description', () => {
    expect(metadata.description).toBe("Un espace numérique conçu pour rester en orbite avec votre communauté et vos amis.");
  });
});
