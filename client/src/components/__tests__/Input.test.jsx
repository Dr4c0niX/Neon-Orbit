import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import Input from '../Input';

describe('Input Component', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('affiche le label et l\'input correctement', () => {
    render(
      <Input 
        label="Email" 
        placeholder="Entrez votre email" 
        value="" 
        onChange={() => {}} 
      />
    );
    expect(screen.getByText('Email')).toBeInTheDocument();
    expect(screen.getByPlaceholderText('Entrez votre email')).toBeInTheDocument();
  });

  it('appelle onChange quand l\'utilisateur tape du texte', () => {
    const mockOnChange = vi.fn();
    render(
      <Input 
        label="Username" 
        value="" 
        onChange={mockOnChange} 
      />
    );

    const input = screen.getByRole('textbox');
    fireEvent.change(input, { target: { value: 'john_doe' } });

    expect(mockOnChange).toHaveBeenCalledTimes(1);
  });
  
  it('affiche la valeur passée en prop', () => {
    render(
      <Input 
        label="Email" 
        value="test@example.com" 
        onChange={() => {}} 
      />
    );
    const input = screen.getByRole('textbox');
    expect(input).toHaveValue('test@example.com');
  });
  
  it('applique l\'attribut required quand spécifié', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        required={true} 
        value="" 
        onChange={() => {}} 
      />
    );
    const input = document.querySelector('input');
    expect(input).toBeRequired();
  });

  it('utilise le type spécifié (email)', () => {
    render(
      <Input 
        label="Email" 
        type="email" 
        value="" 
        onChange={() => {}} 
      />
    );
    const input = screen.getByRole('textbox');
    expect(input).toHaveAttribute('type', 'email');
  });

  it('accepte l\'attribut accept pour les fichiers', () => {
    render(
      <Input 
        label="Avatar" 
        type="file" 
        accept="image/*" 
        value="" 
        onChange={() => {}} 
      />
    );
    const input = document.querySelector('input[type="file"]');
    expect(input).toHaveAttribute('accept', 'image/*');
  });

  it('masque le texte par défaut pour un input password', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        value="secret123" 
        onChange={() => {}} 
      />
    );
    const input = document.querySelector('input');
    expect(input).toHaveAttribute('type', 'password');
  });

  it('affiche le bouton de toggle pour les passwords', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        value="" 
        onChange={() => {}} 
      />
    );
    const toggleButton = screen.getByRole('button');
    expect(toggleButton).toBeInTheDocument();
  });

  it('change le type d\'input de password à text au clic', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        value="secret123" 
        onChange={() => {}} 
      />
    );
    const input = document.querySelector('input');
    const toggleButton = screen.getByRole('button');
    expect(input).toHaveAttribute('type', 'password');
    fireEvent.click(toggleButton);
    expect(input).toHaveAttribute('type', 'text');
    fireEvent.click(toggleButton);
    expect(input).toHaveAttribute('type', 'password');
  });

  it('n\'affiche pas le bouton de toggle pour les inputs non-password', () => {
    render(
      <Input 
        label="Email" 
        type="text" 
        value="" 
        onChange={() => {}} 
      />
    );
    const toggleButton = screen.queryByRole('button');
    expect(toggleButton).not.toBeInTheDocument();
  });

  it('applique les classes CSS de base correctement', () => {
    render(
      <Input 
        label="Test" 
        value="" 
        onChange={() => {}} 
      />
    );
    const input = screen.getByRole('textbox');
    expect(input).toHaveClass('w-full');
    expect(input).toHaveClass('bg-white/5');
    expect(input).toHaveClass('border-white/10');
  });

  it('ajoute un padding droit pour les inputs password', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        value="" 
        onChange={() => {}} 
      />
    );
    const input = document.querySelector('input');
    expect(input).toHaveClass('pr-12');
  });

  // CORRIGÉ - Test 13: La classe CSS uppercase n'est pas appliquée en JS
  it('applique la classe uppercase au label', () => {
    render(
      <Input 
        label="mon label" 
        value="" 
        onChange={() => {}} 
      />
    );
    // Le texte reste "mon label" mais la classe CSS est présente
    const label = screen.getByText('mon label');
    expect(label).toHaveClass('uppercase');
  });

  it('affiche le placeholder correctement', () => {
    const placeholderText = 'Tapez votre texte ici...';
    render(
      <Input 
        label="Test" 
        placeholder={placeholderText} 
        value="" 
        onChange={() => {}} 
      />
    );
    expect(screen.getByPlaceholderText(placeholderText)).toBeInTheDocument();
  });

  it('affiche l\'icône œil barré quand le password est visible', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        value="secret" 
        onChange={() => {}} 
      />
    );

    const toggleButton = screen.getByRole('button');
    fireEvent.click(toggleButton);
    const eyeSlashIcon = toggleButton.querySelector('svg path[d*="M3.98"]');
    expect(eyeSlashIcon).toBeInTheDocument();
  });

  it('affiche l\'icône œil normal quand le password est masqué', () => {
    render(
      <Input 
        label="Password" 
        type="password" 
        value="secret" 
        onChange={() => {}} 
      />
    );
    const toggleButton = screen.getByRole('button');
    const eyeIcon = toggleButton.querySelector('svg path[d*="M2.036"]');
    expect(eyeIcon).toBeInTheDocument();
  });
});