# Guide des Tests Unitaires Frontend (Next.js / Vitest)

Ce document explique comment écrire, exécuter et vérifier la couverture (coverage) des tests unitaires pour l'application client Next.js.

## 1. Prérequis : Installation des outils

Le projet utilise **Vitest** comme runner de tests (plus rapide que Jest) et **React Testing Library** pour interagir avec les composants.

### Installer les dépendances (une seule fois)
```bash
cd client
npm install
```

Les paquets principaux sont :
- `vitest` : Le moteur de test
- `@testing-library/react` : Pour manipuler le DOM React (render, click, etc.)
- `@testing-library/jest-dom` : Pour les assertions lisibles (ex: `toBeInTheDocument`)
- `@vitest/coverage-v8` : Pour générer les rapports de couverture

---

## 2. Comment lancer les tests ?

Il existe plusieurs commandes principales à connaître.

### Lancer tous les tests simplement
Cette commande exécute tous les fichiers de test (`.test.jsx` ou `.spec.jsx`).

```bash
npm run test
```

### Lancer les tests en mode watch (recommandé pendant le développement)
Cette commande relance automatiquement les tests à chaque modification de fichier.

```bash
npm run test:watch
```

### Lancer les tests et générer un rapport de couverture
Cette commande lance les tests et analyse quelles lignes de code ont été réellement testées.

```bash
npm run test:coverage
```

Une fois la commande terminée, ouvre le fichier `coverage/index.html` généré dans le dossier `client/coverage/` pour voir le résultat visuel (lignes vertes = testées, rouges = non testées).

---

## 3. Architecture des Tests

Pour ce projet, nous utilisons des **Tests Unitaires à côté du code**.
Les fichiers de test sont placés dans un dossier `__tests__/` ou directement à côté du composant testé.

Exemple pour un composant Chat :
- Code source : `src/components/Chat/ChatBox.jsx`
- Fichier de test : `src/components/Chat/__tests__/ChatBox.test.jsx`

Convention de nommage :
- `*.test.jsx` : Tests de composants React
- `*.test.js` : Tests de fonctions utilitaires

---

## 4. Architecture Frontend : Séparation des Préoccupations

Nous suivons une **Clean Architecture** côté client également :

- **Composants UI** : Dans `src/components/`. Ils affichent les données et émettent des événements.
- **Hooks Métier** : Dans `src/hooks/`. Ils gèrent la logique (WebSocket, état, etc.).
- **Services** : Dans `src/services/`. Ils communiquent avec l'API/WebSocket.
- **Utils** : Dans `src/utils/`. Fonctions utilitaires réutilisables.

**Règle importante** : Les composants ne doivent **jamais** contenir de logique complexe. Ils délèguent aux hooks.

Exemple d'import dans un composant :
```javascript
import { useChatRoom } from '@/hooks/useChatRoom';
```

---

## 5. Comment écrire un nouveau test ?

Pour tester un composant ou un hook sans se connecter au vrai serveur WebSocket, nous utilisons le **Mocking**.

### Le principe

1. **Ne pas utiliser le vrai WebSocket** : Dans les tests, on ne se connecte pas au serveur.
2. **Créer un Mock** : On simule le comportement du service/hook avec `vi.mock()`.
3. **Injecter le Mock** : Vitest remplace automatiquement les imports.

### Exemple de Test de Composant

Voici à quoi ressemble un test standard pour un composant React :

```javascript
// src/components/Chat/__tests__/ChatBox.test.jsx
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import ChatBox from '../ChatBox';
import { useChatRoom } from '@/hooks/useChatRoom';

// 1. Mock du hook personnalisé
vi.mock('@/hooks/useChatRoom', () => ({
  useChatRoom: vi.fn()
}));

// 2. Tests groupés
describe('ChatBox Component', () => {
  beforeEach(() => {
    vi.clearAllMocks(); // Réinitialiser les mocks entre chaque test
    
    // Configuration par défaut du mock
    useChatRoom.mockReturnValue({
      messages: [
        { id: '1', user: 'Alice', content: 'Hello', timestamp: Date.now() }
      ],
      sendMessage: vi.fn(),
      isConnected: true
    });
  });

  it('affiche les messages reçus', () => {
    // A. Préparation (Arrange)
    render(<ChatBox roomId="room-1" />);

    // B. Vérification (Assert)
    expect(screen.getByText('Hello')).toBeInTheDocument();
    expect(screen.getByText('Alice')).toBeInTheDocument();
  });

  it('envoie un message lors du clic sur le bouton', () => {
    // A. Préparation
    const mockSendMessage = vi.fn();
    useChatRoom.mockReturnValue({
      messages: [],
      sendMessage: mockSendMessage,
      isConnected: true
    });

    render(<ChatBox roomId="room-1" />);

    // B. Action (Act)
    const input = screen.getByPlaceholderText('Votre message...');
    const button = screen.getByRole('button', { name: /envoyer/i });

    fireEvent.change(input, { target: { value: 'Test message' } });
    fireEvent.click(button);

    // C. Vérification
    expect(mockSendMessage).toHaveBeenCalledWith('Test message');
  });

  it('désactive le bouton si non connecté', () => {
    // A. Préparation
    useChatRoom.mockReturnValue({
      messages: [],
      sendMessage: vi.fn(),
      isConnected: false
    });

    render(<ChatBox roomId="room-1" />);

    // B. Vérification
    const button = screen.getByRole('button', { name: /envoyer/i });
    expect(button).toBeDisabled();
  });
});
```

### Exemple de Test de Hook

Pour tester un hook personnalisé, utilisez `renderHook` de `@testing-library/react` :

```javascript
// src/hooks/__tests__/useChatRoom.test.js
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { renderHook, waitFor, act } from '@testing-library/react';
import { useChatRoom } from '../useChatRoom';
import * as websocketService from '@/services/websocket';

// Mock du service WebSocket
vi.mock('@/services/websocket', () => ({
  connect: vi.fn(),
  sendMessage: vi.fn(),
  disconnect: vi.fn(),
  onMessage: vi.fn()
}));

describe('useChatRoom Hook', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('initialise avec un tableau de messages vide', () => {
    // A. Préparation & Action
    const { result } = renderHook(() => useChatRoom('room-1'));

    // B. Vérification
    expect(result.current.messages).toEqual([]);
    expect(result.current.isConnected).toBe(false);
  });

  it('se connecte au WebSocket au montage', () => {
    // A. Action
    renderHook(() => useChatRoom('room-1'));

    // B. Vérification
    expect(websocketService.connect).toHaveBeenCalledWith('room-1');
  });

  it('ajoute un message à la liste lors de la réception', async () => {
    // A. Préparation
    let messageCallback;
    websocketService.onMessage.mockImplementation((cb) => {
      messageCallback = cb;
    });

    const { result } = renderHook(() => useChatRoom('room-1'));

    // B. Action - Simuler la réception d'un message
    const newMessage = { 
      id: '1', 
      user: 'Bob', 
      content: 'Hi', 
      timestamp: Date.now() 
    };

    act(() => {
      messageCallback(newMessage);
    });

    // C. Vérification
    await waitFor(() => {
      expect(result.current.messages).toHaveLength(1);
      expect(result.current.messages[0].content).toBe('Hi');
    });
  });

  it('envoie un message via le service WebSocket', () => {
    // A. Préparation
    const { result } = renderHook(() => useChatRoom('room-1'));

    // B. Action
    act(() => {
      result.current.sendMessage('Hello World');
    });

    // C. Vérification
    expect(websocketService.sendMessage).toHaveBeenCalledWith('Hello World');
  });
});
```

### Exemple de Test de Fonction Utilitaire

Pour tester une fonction simple :

```javascript
// src/utils/__tests__/formatDate.test.js
import { describe, it, expect } from 'vitest';
import { formatDate, isToday } from '../formatDate';

describe('formatDate Utils', () => {
  it('formate une date au format FR', () => {
    const date = new Date('2026-02-06T10:30:00');
    const result = formatDate(date);
    
    expect(result).toBe('06/02/2026 10:30');
  });

  it('détecte si une date est aujourd\'hui', () => {
    const today = new Date();
    const yesterday = new Date(Date.now() - 86400000);

    expect(isToday(today)).toBe(true);
    expect(isToday(yesterday)).toBe(false);
  });

  it('gère les dates invalides', () => {
    const invalidDate = new Date('invalid');
    
    expect(formatDate(invalidDate)).toBe('Date invalide');
  });
});
```

---

## 6. Bonnes Pratiques

### Structure d'un test (AAA Pattern)
Chaque test doit suivre cette structure :

1. **Arrange** (Préparation) : Créer les mocks, rendre le composant
2. **Act** (Action) : Simuler une interaction utilisateur
3. **Assert** (Vérification) : Vérifier le résultat attendu

### Matchers courants

```javascript
// Présence dans le DOM
expect(element).toBeInTheDocument();
expect(element).not.toBeInTheDocument();

// Visibilité
expect(element).toBeVisible();
expect(element).not.toBeVisible();

// Contenu texte
expect(element).toHaveTextContent('Hello');
expect(element).toHaveTextContent(/hello/i); // Insensible à la casse

// Attributs
expect(input).toHaveValue('test');
expect(button).toBeDisabled();
expect(button).toBeEnabled();
expect(checkbox).toBeChecked();

// Classes CSS
expect(element).toHaveClass('active');

// Appels de fonction
expect(mockFn).toHaveBeenCalled();
expect(mockFn).toHaveBeenCalledTimes(1);
expect(mockFn).toHaveBeenCalledWith('arg1', 'arg2');

// Tableaux et objets
expect(array).toHaveLength(3);
expect(array).toContain('value');
expect(object).toEqual({ key: 'value' });
```

### Règles d'Or

> **Jamais de connexion réseau réelle dans les tests unitaires !**
> Utilisez toujours `vi.mock()` pour simuler les services externes (API, WebSocket, etc.).

> **Testez le comportement, pas l'implémentation.**
> Préférez tester ce que l'utilisateur voit plutôt que les détails internes du code.

> **Un test = Une fonctionnalité.**
> Évitez les tests qui vérifient plusieurs choses à la fois.

---

## 7. Déboguer les tests

Si un test échoue :

1. Utilisez `screen.debug()` pour afficher le DOM actuel :
   ```javascript
   screen.debug(); // Affiche tout le DOM
   screen.debug(element); // Affiche un élément spécifique
   ```

2. Lancez un seul test avec `.only` :
   ```javascript
   it.only('ce test uniquement', () => { 
     // ... 
   });
   ```

3. Vérifiez les mocks avec `console.log` :
   ```javascript
   console.log(mockFunction.mock.calls); // Tous les appels
   console.log(mockFunction.mock.calls[0]); // Premier appel
   ```

4. Utilisez `waitFor` pour les actions asynchrones :
   ```javascript
   await waitFor(() => {
     expect(screen.getByText('Chargé')).toBeInTheDocument();
   });
   ```

---

## 8. Couverture de Code (Coverage)

Un bon projet vise **80% de couverture minimum**.

Pour voir quels fichiers manquent de tests :
```bash
npm run test:coverage
```

Le rapport HTML généré indique :
- **Statements** : % de lignes exécutées
- **Branches** : % de conditions if/else testées
- **Functions** : % de fonctions appelées
- **Lines** : % de lignes de code couvertes

Priorisez les tests sur :
1. La logique métier (hooks, services)
2. Les composants critiques (formulaires, authentification)
3. Les utilitaires réutilisés partout

---

## 9. Configuration Vitest

Le fichier `vitest.config.js` à la racine du projet `client/` contient :

```javascript
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src')
    }
  },
  test: {
    environment: 'jsdom', // Simule un navigateur
    setupFiles: './src/test/setup.js', // Setup global
    coverage: {
      provider: 'v8',
      reporter: ['text', 'html', 'lcov'],
      exclude: [
        'node_modules/',
        'src/test/',
        '**/*.test.js',
        '**/*.test.jsx'
      ]
    }
  }
});
```

Le fichier `src/test/setup.js` contient les imports globaux :

```javascript
import '@testing-library/jest-dom';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

// Nettoyer après chaque test
afterEach(() => {
  cleanup();
});

// Mock global de window.matchMedia (pour les composants responsifs)
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: (query) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => {}
  })
});
```

---

## 10. Configuration package.json

Ajoutez ces scripts dans votre `package.json` :

```json
{
  "scripts": {
    "test": "vitest run",
    "test:watch": "vitest",
    "test:coverage": "vitest run --coverage",
    "test:ui": "vitest --ui"
  }
}
```

---

## Résumé des Commandes

| Commande | Description |
|----------|-------------|
| `npm run test` | Lance tous les tests une fois |
| `npm run test:watch` | Mode watch (auto-reload) |
| `npm run test:coverage` | Génère le rapport de couverture |
| `npm run test:ui` | Interface graphique pour voir les tests |
| `npm run test -- MyComponent` | Lance uniquement les tests contenant "MyComponent" |

---

**Besoin d'aide ?** Consultez la documentation officielle :
- [Vitest](https://vitest.dev/)
- [React Testing Library](https://testing-library.com/react)