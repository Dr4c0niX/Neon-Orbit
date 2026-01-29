/*pub trait UserRepository {
    fn find_by_username(&self, username: &str) -> Result<Option<User>, Error>;
    fn create(&self, new_user: NewUser) -> Result<User, Error>;
}
```

Ton service ne connaîtra que ce trait, pas Diesel directement.

---

### 3. repositories/diesel/user_repository.rs

L'implémentation concrète qui utilise ton `schema.rs` et le pool de connexion.

---

### 4. services/auth_service.rs

La logique métier :

- `register()` → valide les données, hash le mot de passe, appelle le repository
- `login()` → vérifie le mot de passe avec bcrypt, génère le JWT

Ce service reçoit un `impl UserRepository` en paramètre (injection de dépendances).

---

### 5. handlers/auth.rs

Les routes Axum :

- `POST /auth/register`
- `POST /auth/login`

Elles reçoivent le JSON, appellent le service, renvoient la réponse HTTP.

---

### 6. main.rs

Tu modifies pour :

- Créer le repository Diesel
- Créer le service avec le repository injecté
- Configurer les routes Axum
- Lancer le serveur sur le port 8080

---

## Point important pour Docker

Ton API Rust doit se connecter à PostgreSQL via le nom du service Docker, pas `localhost`. Dans ton `.env` :
```
DATABASE_URL=postgres://user:password@postgres:5432/nom_db */