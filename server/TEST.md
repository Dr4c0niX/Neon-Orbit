# Guide des Tests Unitaires (Rust)

Ce document explique comment écrire, exécuter et vérifier la couverture (coverage) des tests unitaires pour le serveur Rust.

## 1. Prérequis : Installation des outils

Pour visualiser le **code coverage** (pourcentage de code testé), il faut installer l'outil `cargo-tarpaulin`.

### Installer Tarpaulin (une seule fois)
```bash
cargo install cargo-tarpaulin
```

---

## 2. Comment lancer les tests ?

Il existe deux commandes principales à connaître.

### Lancer tous les tests simplements
Cette commande compile le projet en mode test et exécute toutes les fonctions annotées avec `#[test]` ou `#[tokio::test]`.

```bash
cargo test
```

### Lancer les tests et générer un rapport de couverture
Cette commande lance les tests et analyse quelles lignes de code ont été réellement exécutées.

```bash
# Génère un fichier tarpaulin-report.html lisible dans un navigateur
cargo tarpaulin --out Html
```
Une fois la commande terminée, ouvre le fichier `tarpaulin-report.html` généré à la racine pour voir le résultat visuel (lignes vertes = testées, rouges = non testées).

---

## 3. Architecture des Tests

Pour ce projet, nous utilisons des **Tests Unitaires Internes**.
Cela signifie que les fichiers de test se trouvent directement à côté du code source qu'ils testent, dans les sous-dossiers `src/`.

Par exemple, pour le module WebSocket :
*   Code source : `src/websocket/handler.rs`
*   Fichier de test : `src/websocket/tests.rs`

Le fichier `tests.rs` est déclaré dans le module parent (`mod.rs`) avec une condition spéciale pour n'être compilé que lors des tests :

```rust
// src/websocket/mod.rs
#[cfg(test)]
mod tests;
```

---

## 4. Architecture Data : Le Pattern Repository

Nous utilisons une **Clean Architecture** pour séparer l'accès aux données (DB) de la logique métier (Websocket/HTTP).

*   **Traits (Interfaces)** : Définis dans `src/repositories/`. Ils décrivent *ce qu'on peut faire* (ex: `save_message`) sans dire *comment*.
*   **Implémentations (Infrastructure)** : Aussi dans `src/repositories/`. Ce sont les classes qui parlent réellement à Mongo ou Postgres (ex: `MongoRepo`).
*   **Logique Métier** : Dans `src/websocket/` ou `src/handlers/`. Ces fichiers n'utilisent **jamais** Mongo directement, mais toujours le Trait.

Exemple d'import dans un fichier métier :
```rust
use crate::repositories::message_repository::MessageRepository;
```

---

## 5. Comment écrire un nouveau test ?

Pour écrire un test sans avoir besoin de lancer MongoDB ou Postgres (ce qui rend les tests lents et fragiles), nous utilisons le **Mocking**.

### Le principe

1.  **Ne pas utiliser `MongoRepo`** : Dans les tests, on n'utilise pas la vraie DB.
2.  **Créer un Mock** : On implémente le Trait (ex: `MessageRepository`) sur une structure temporaire qui stocke les données en mémoire (RAM).
3.  **Injecter le Mock** : On donne cette fausse DB au State du serveur.

### Exemple de Test (Template)

Voici à quoi ressemble un fichier de test standard (`src/websocket/tests.rs`) :

```rust
use crate::repositories::message_repository::{MessageRepository, DbError};

// 1. Définition du Mock (La fausse DB)
struct MockRepo {
    pub stored_data: Arc<Mutex<Vec<String>>>, // "La DB en mémoire"
}

// Implémentation du Trait sur le Mock
impl MessageRepository for MockRepo {
    fn save_message(&self, data: ...) -> ... {
        self.stored_data.lock().unwrap().push(data); // Sauvegarde fake
        Ok(())
    }
}

// 2. La fonction de test
#[tokio::test]
async fn test_ma_fonctionnalite() {
    // A. Préparation (Arrange)
    let mock = MockRepo { ... };
    let app_state = WsState::new(Arc::new(mock)); // On injecte le Mock !

    // B. Action (Act)
    // Lancer une action (ex: connexion client, envoi message...)

    // C. Vérification (Assert)
    // Vérifier que la donnée est bien dans le tableau mémoire du Mock
    assert_eq!(mock.stored_data.len(), 1); 
}
```

### Règle d'Or
> **Jamais de connexion réseau ou base de données réelle dans les tests unitaires !**
> Utilisez toujours les Traits de `src/repositories` pour abstraire la base de données.