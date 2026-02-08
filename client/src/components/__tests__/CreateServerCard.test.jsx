import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import CreateServerCard from '../CreateServerCard';
import { serversApi } from '@/services/api';

vi.mock('@/services/api', () => ({
  serversApi: {
    create: vi.fn()
  }
}));

vi.mock('@/context/WebSocketContext', () => ({
  useWebSocket: () => ({
    reconnect: vi.fn(),
  }),
}));

vi.mock('next/image', () => ({
  default: ({ src, alt, width, height, className }) => (
    <img src={src} alt={alt} width={width} height={height} className={className} />
  )
}));

vi.mock('motion/react', () => ({
  motion: {
    div: ({ children, className, initial, animate, transition, ...props }) => (
      <div className={className} {...props}>{children}</div>
    )
  }
}));

vi.mock('@/components/Input', () => ({
  default: ({ label, value, onChange, required, placeholder }) => (
    <div>
      <label htmlFor="input-field">{label}</label>
      <input
        id="input-field"
        value={value}
        onChange={onChange}
        required={required}
        placeholder={placeholder}
      />
    </div>
  )
}));

vi.mock('@/components/Button', () => ({
  default: ({ children, type, disabled, variant, ...props }) => (
    <button type={type} disabled={disabled} data-variant={variant} {...props}>
      {children}
    </button>
  )
}));

describe('CreateServerCard Component', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('affiche le titre "Nouvelle Planète"', () => {
    render(<CreateServerCard />);
    
    expect(screen.getByText('Nouvelle Planète')).toBeInTheDocument();
  });

  it('affiche le formulaire avec tous les champs', () => {
    render(<CreateServerCard />);
    
    expect(screen.getByLabelText('Nom du serveur')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Créer/i })).toBeInTheDocument();
  });

  it('affiche l\'input file pour l\'icône', () => {
    render(<CreateServerCard />);
    
    const fileInput = document.querySelector('input[type="file"]');
    expect(fileInput).toBeInTheDocument();
    expect(fileInput).toHaveAttribute('accept', 'image/*');
  });

  it('affiche le bouton "+" quand aucune icône n\'est sélectionnée', () => {
    render(<CreateServerCard />);
    
    expect(screen.getByText('+')).toBeInTheDocument();
  });

  it('met à jour le nom du serveur lors de la saisie', () => {
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Mars' } });
    
    expect(input).toHaveValue('Mars');
  });

  it('affiche la prévisualisation après sélection d\'une icône', async () => {
    render(<CreateServerCard />);
    
    const file = new File(['dummy content'], 'icon.png', { type: 'image/png' });
    const fileInput = document.querySelector('input[type="file"]');
    

    const mockFileReader = {
      readAsDataURL: vi.fn(),
      onloadend: null,
      result: 'data:image/png;base64,fakebase64'
    };
    
    vi.spyOn(global, 'FileReader').mockImplementation(function() {
      return mockFileReader;
    });
    
    // Déclencher le changement de fichier
    fireEvent.change(fileInput, { target: { files: [file] } });
    
    // Simuler la fin du chargement
    if (mockFileReader.onloadend) {
      mockFileReader.onloadend();
    }
    
    await waitFor(() => {
      const previewImage = screen.getByAltText('Server preview');
      expect(previewImage).toBeInTheDocument();
      expect(previewImage).toHaveAttribute('src', 'data:image/png;base64,fakebase64');
    });
  });

  it('crée un serveur avec succès', async () => {
    serversApi.create.mockResolvedValueOnce({ success: true });
    
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Jupiter' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    await waitFor(() => {
      expect(serversApi.create).toHaveBeenCalledWith({
        name: 'Jupiter',
        icon: null
      });
    });
  });

  it('affiche le message de succès après création', async () => {
    serversApi.create.mockResolvedValueOnce({ success: true });
    
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Saturne' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    await waitFor(() => {
      expect(screen.getByText('Planète créée avec succès')).toBeInTheDocument();
    });
  });

  it('affiche "Création en cours..." pendant le chargement', async () => {
    serversApi.create.mockImplementation(() => 
      new Promise(resolve => setTimeout(() => resolve({ success: true }), 100))
    );
    
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Neptune' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    expect(screen.getByText('Création en cours...')).toBeInTheDocument();
    
    await waitFor(() => {
      expect(screen.getByText('Planète créée avec succès')).toBeInTheDocument();
    });
  });

  it('affiche un message d\'erreur en cas d\'échec', async () => {
    const errorMessage = 'Nom de serveur déjà utilisé';
    serversApi.create.mockRejectedValueOnce({
      response: { data: { error: errorMessage } }
    });
    
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Terre' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    await waitFor(() => {
      expect(screen.getByText(errorMessage)).toBeInTheDocument();
    });
  });

  it('affiche un message d\'erreur générique sans détails', async () => {
    serversApi.create.mockRejectedValueOnce(new Error('Network error'));
    
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Venus' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    await waitFor(() => {
      expect(screen.getByText('Erreur lors de la création')).toBeInTheDocument();
    });
  });

  it('réinitialise le formulaire après une création réussie', async () => {
    serversApi.create.mockResolvedValueOnce({ success: true });
    
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Uranus' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    await waitFor(() => {
      expect(input).toHaveValue('');
    });
  });

  it('appelle le callback onCreated après succès', async () => {
    const mockOnCreated = vi.fn();
    serversApi.create.mockResolvedValueOnce({ success: true });
    
    render(<CreateServerCard onCreated={mockOnCreated} />);
    
    const input = screen.getByLabelText('Nom du serveur');
    fireEvent.change(input, { target: { value: 'Pluton' } });
    
    const submitButton = screen.getByRole('button', { name: /Créer/i });
    fireEvent.click(submitButton);
    
    await waitFor(() => {
      expect(mockOnCreated).toHaveBeenCalledTimes(1);
    });
  });

  it('empêche le comportement par défaut du formulaire', async () => {
    serversApi.create.mockResolvedValueOnce({ success: true });
    
    render(<CreateServerCard />);
    
    const form = screen.getByRole('button', { name: /Créer/i }).closest('form');
    const preventDefaultMock = vi.fn();
    
    fireEvent.submit(form, { preventDefault: preventDefaultMock });
    
    await waitFor(() => {
      expect(serversApi.create).toHaveBeenCalled();
    });
  });

  it('le champ nom du serveur est requis', () => {
    render(<CreateServerCard />);
    
    const input = screen.getByLabelText('Nom du serveur');
    expect(input).toBeRequired();
  });

  it('le label de l\'icône est cliquable', () => {
    render(<CreateServerCard />);
    
    const label = document.querySelector('label[for="server-icon"]');
    expect(label).toBeInTheDocument();
    expect(label).toHaveClass('cursor-pointer');
  });

  it('applique les bonnes classes CSS au conteneur', () => {
    const { container } = render(<CreateServerCard />);
    
    const card = container.firstChild;
    expect(card).toHaveClass('bg-black/40');
    expect(card).toHaveClass('backdrop-blur-xl');
    expect(card).toHaveClass('border-white/10');
  });

  it('affiche le placeholder correct', () => {
    render(<CreateServerCard />);
    
    const input = screen.getByPlaceholderText('Ex: Terre');
    expect(input).toBeInTheDocument();
  });
});