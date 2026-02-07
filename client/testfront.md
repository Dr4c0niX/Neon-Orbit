# Guide des Tests Frontend (Next.js + Vitest)

## 1. Installation

```bash
cd client
npm install
```

**Dépendances clés** :
- `vitest` - Runner de tests
- `@testing-library/react` - Manipulation du DOM React
- `@testing-library/jest-dom` - Assertions lisibles
- `@vitest/coverage-v8` - Rapports de couverture

---

## 2. Commandes

```bash
npm run test              # Lance tous les tests
npm run test:watch        # Mode watch (auto-reload)
npm run coverage          # Tests + rapport de couverture
npm run test:ui           # Interface graphique
```

Le rapport de couverture est généré dans `client/coverage/index.html`.

---

## 3. Architecture des Tests

**Structure** :
```
src/components/Chat/ChatBox.jsx
src/components/Chat/__tests__/ChatBox.test.jsx
```

**Convention** :
- `*.test.jsx` - Tests de composants
- `*.test.js` - Tests de fonctions

---

## 4. Architecture Frontend

- **Composants** (`src/components/`) - Affichage uniquement
- **Hooks** (`src/hooks/`) - Logique métier
- **Services** (`src/services/`) - API/WebSocket
- **Utils** (`src/utils/`) - Fonctions réutilisables

**Règle** : Pas de logique complexe dans les composants.

---

## 5. Écrire un Test

### Test de Composant

```javascript
// src/components/Chat/__tests__/ChatBox.test.jsx
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import ChatBox from '../ChatBox';
import { useChatRoom } from '@/hooks/useChatRoom';

vi.mock('@/hooks/useChatRoom', () => ({
  useChatRoom: vi.fn()
}));

describe('ChatBox Component', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useChatRoom.mockReturnValue({
      messages: [{ id: '1', user: 'Alice', content: 'Hello', timestamp: Date.now() }],
      sendMessage: vi.fn(),
      isConnected: true
    });
  });

  it('affiche les messages', () => {
    render(<ChatBox roomId="room-1" />);
    expect(screen.getByText('Hello')).toBeInTheDocument();
  });

  it('envoie un message', () => {
    const mockSend = vi.fn();
    useChatRoom.mockReturnValue({
      messages: [],
      sendMessage: mockSend,
      isConnected: true
    });

    render(<ChatBox roomId="room-1" />);
    
    fireEvent.change(screen.getByPlaceholderText('Votre message...'), 
      { target: { value: 'Test' } });
    fireEvent.click(screen.getByRole('button', { name: /envoyer/i }));

    expect(mockSend).toHaveBeenCalledWith('Test');
  });
});
```

### Test de Hook

```javascript
// src/hooks/__tests__/useChatRoom.test.js
import { describe, it, expect, vi } from 'vitest';
import { renderHook, act, waitFor } from '@testing-library/react';
import { useChatRoom } from '../useChatRoom';
import * as websocketService from '@/services/websocket';

vi.mock('@/services/websocket', () => ({
  connect: vi.fn(),
  sendMessage: vi.fn(),
  disconnect: vi.fn(),
  onMessage: vi.fn()
}));

describe('useChatRoom Hook', () => {
  it('initialise correctement', () => {
    const { result } = renderHook(() => useChatRoom('room-1'));
    
    expect(result.current.messages).toEqual([]);
    expect(websocketService.connect).toHaveBeenCalledWith('room-1');
  });

  it('envoie un message', () => {
    const { result } = renderHook(() => useChatRoom('room-1'));
    
    act(() => {
      result.current.sendMessage('Hello');
    });

    expect(websocketService.sendMessage).toHaveBeenCalledWith('Hello');
  });
});
```

### Test de Fonction

```javascript
// src/utils/__tests__/formatDate.test.js
import { describe, it, expect } from 'vitest';
import { formatDate } from '../formatDate';

describe('formatDate', () => {
  it('formate une date', () => {
    const date = new Date('2026-02-06T10:30:00');
    expect(formatDate(date)).toBe('06/02/2026 10:30');
  });

  it('gère les erreurs', () => {
    expect(formatDate(new Date('invalid'))).toBe('Date invalide');
  });
});
```

---

## 6. Matchers Utiles

```javascript
// DOM
expect(element).toBeInTheDocument();
expect(element).toBeVisible();

// Contenu
expect(element).toHaveTextContent('Hello');
expect(input).toHaveValue('test');

// État
expect(button).toBeDisabled();
expect(checkbox).toBeChecked();

// Fonctions
expect(mockFn).toHaveBeenCalled();
expect(mockFn).toHaveBeenCalledWith('arg');
```

---

## 7. Débogage

```javascript
// Afficher le DOM
screen.debug();

// Test unique
it.only('test isolé', () => { /* ... */ });

// Actions asynchrones
await waitFor(() => {
  expect(screen.getByText('Chargé')).toBeInTheDocument();
});
```

---

## 8. Configuration

**vitest.config.js** :

```javascript
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: { '@': path.resolve(__dirname, './src') }
  },
  test: {
    environment: 'jsdom',
    setupFiles: './src/test/setup.js',
    coverage: {
      provider: 'v8',
      reporter: ['text', 'html', 'lcov'],
      exclude: ['node_modules/', 'src/test/', '**/*.test.js']
    }
  }
});
```

**src/test/setup.js** :

```javascript
import '@testing-library/jest-dom';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

afterEach(() => cleanup());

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

## 9. Règles d'Or

✅ Toujours mocker les appels réseau  
✅ Tester le comportement utilisateur, pas l'implémentation  
✅ Un test = Une fonctionnalité  
✅ Viser 80% de couverture minimum  

---

**Docs** : [Vitest](https://vitest.dev/) • [React Testing Library](https://testing-library.com/react)