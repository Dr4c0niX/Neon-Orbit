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
Cette commande exécute tous les fichiers de test (`.test.tsx` ou `.spec.tsx`).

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
- Code source : `src/components/Chat/ChatBox.tsx`
- Fichier de test : `src/components/Chat/__tests__/ChatBox.test.tsx`

Convention de nommage :
- `*.test.tsx` : Tests de composants React
- `*.test.ts` : Tests de fonctions utilitaires

---

## 4. Architecture Frontend : Séparation des Préoccupations

Nous suivons une **Clean Architecture** côté client également :

- **Composants UI** : Dans `src/components/`. Ils affichent les données et émettent des événements.
- **Hooks Métier** : Dans `src/hooks/`. Ils gèrent la logique (WebSocket, état, etc.).
- **Services** : Dans `src/services/`. Ils communiquent avec l'API/WebSocket.
- **Types** : Dans `src/types/`. Définitions TypeScript partagées.

**Règle importante** : Les composants ne doivent **jamais** contenir de logique complexe. Ils délèguent aux hooks.

Exemple d'import dans un composant :
```typescript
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

```typescript
// src/components/Chat/__tests__/ChatBox.test.tsx
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import ChatBox from '../ChatBox';

// 1. Mock du hook personnalisé
vi.mock('@/hooks/useChatRoom', () => ({
  useChatRoom: vi.fn(() => ({
    messages: [
      { id: '1', user: 'Alice', content: 'Hello', timestamp: Date.now() }
    ],
    sendMessage: vi.fn(),
    isConnected: true
  }))
}));

// 2. Tests groupés
describe('ChatBox Component', () => {
  beforeEach(() => {
    vi.clearAllMocks(); // Réinitialiser les mocks entre chaque test
  });

  it('affiche les messages reçus', () => {
    // A. Préparation (Arrange)
    render(<ChatBox roomId="room-1" />);

    // B. Vérification (Assert)
    expect(screen.getByText('Hello')).toBeInTheDocument();
    expect(screen.getByText('Alice')).toBeInTheDocument();
  });

  it('envoie un message lors du clic sur le bouton', async () => {
    // A. Préparation
    const mockSendMessage = vi.fn();
    vi.mocked(useChatRoom).mockReturnValue({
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
});
```

### Exemple de Test de Hook

Pour tester un hook personnalisé, utilisez `renderHook` de `@testing-library/react` :

```typescript
// src/hooks/__tests__/useChatRoom.test.ts
import { describe, it, expect, vi } from 'vitest';
import { renderHook, waitFor } from '@testing-library/react';
import { useChatRoom } from '../useChatRoom';

// Mock du service WebSocket
vi.mock('@/services/websocket', () => ({
  connect: vi.fn(),
  sendMessage: vi.fn(),
  disconnect: vi.fn()
}));

describe('useChatRoom Hook', () => {
  it('initialise avec un tableau de messages vide', () => {
    // A. Préparation & Action
    const { result } = renderHook(() => useChatRoom('room-1'));

    // B. Vérification
    expect(result.current.messages).toEqual([]);
    expect(result.current.isConnected).toBe(false);
  });

  it('ajoute un message à la liste lors de la réception', async () => {
    const { result } = renderHook(() => useChatRoom('room-1'));

    // Simuler la réception d'un message
    const newMessage = { id: '1', user: 'Bob', content: 'Hi', timestamp: Date.now() };
    
    // Déclencher l'événement (nécessite un mock plus avancé du WebSocket)
    // ...

    await waitFor(() => {
      expect(result.current.messages).toHaveLength(1);
    });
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

```typescript
// Présence dans le DOM
expect(element).toBeInTheDocument();
expect(element).not.toBeInTheDocument();

// Visibilité
expect(element).toBeVisible();

// Contenu texte
expect(element).toHaveTextContent('Hello');

// Attributs
expect(input).toHaveValue('test');
expect(button).toBeDisabled();

// Appels de fonction
expect(mockFn).toHaveBeenCalledTimes(1);
expect(mockFn).toHaveBeenCalledWith('arg1', 'arg2');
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
   ```typescript
   screen.debug(); // Affiche tout le DOM
   screen.debug(element); // Affiche un élément spécifique
   ```

2. Lancez un seul test avec `.only` :
   ```typescript
   it.only('ce test uniquement', () => { ... });
   ```

3. Vérifiez les mocks avec `console.log` :
   ```typescript
   console.log(vi.mocked(myFunction).mock.calls);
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

Le fichier `vitest.config.ts` à la racine du projet `client/` contient :

```typescript
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  test: {
    environment: 'jsdom', // Simule un navigateur
    setupFiles: './src/test/setup.ts', // Setup global
    coverage: {
      provider: 'v8',
      reporter: ['text', 'html'],
      exclude: ['node_modules/', 'src/test/']
    }
  }
});
```

Le fichier `src/test/setup.ts` contient les imports globaux :

```typescript
import '@testing-library/jest-dom';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

// Nettoyer après chaque test
afterEach(() => {
  cleanup();
});
```

---

## Résumé des Commandes

| Commande | Description |
|----------|-------------|
| `npm run test` | Lance tous les tests une fois |
| `npm run test:watch` | Mode watch (auto-reload) |
| `npm run test:coverage` | Génère le rapport de couverture |
| `npm run test -- MyComponent` | Lance uniquement les tests contenant "MyComponent" |

---

**Besoin d'aide ?** Consultez la documentation officielle :
- [Vitest](https://vitest.dev/)
- [React Testing Library](https://testing-library.com/react)