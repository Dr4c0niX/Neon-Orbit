# NEON ORBIT - Real Time Chat (RTC)

Une application de **chat en temps réel** inspirée de Discord, construite avec **Rust** (backend) et **Next.js** (frontend).

---

## 🚀 Installation & Démarrage

### 1. Pré-requis
- [Docker Desktop](https://www.docker.com/get-started/) (ou Docker Engine + Docker Compose)
- Git

### 2. Cloner le projet
```bash
git clone <URL_DU_REPO>
cd <NOM_DU_DOSSIER>
```

### 3. Configuration de l'environnement

Créez un fichier `.env` à la racine :
```bash
# .env
POSTGRES_USER=your_user
POSTGRES_PASSWORD=your_password
POSTGRES_DB=rtc_db

MONGO_USER=your_user
MONGO_PASSWORD=your_password

MINIO_ROOT_USER=your_user
MINIO_ROOT_PASSWORD=your_password

JWT_SECRET=votre_secret_jwt
```

Dans /client, créez `.env.local` :
```bash
# /client/.env.local
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_MINIO_URL=http://localhost:9000
NEXT_PUBLIC_WS_URL=ws://localhost:8080/ws
```

### 4. Lancer l'application
```bash
docker-compose up --build
```

La première fois, cette commande va télécharger les images, compiler les dépendances Rust et installer les node_modules. **Cela peut prendre quelques minutes.**

### 5. Arrêter l'application
```bash
# Arrêt simple (conserve les données)
docker-compose down

# Arrêt et suppression des volumes (⚠️ supprime les données)
docker-compose down -v
```

---

## 🎯 But du projet

**Neon Orbit** est un **Discord-like** visant à offrir :
- Des serveurs et channels pour organiser les discussions
- Une messagerie **temps réel** via WebSocket
- La gestion de la présence et des indicateurs de frappe
- Le partage de fichiers (avatars, icônes, pièces jointes)
- Un système de permissions clair (owner/admin/member)

---

## ✨ Features principales

- ✅ Messagerie temps réel (WebSocket)
- ✅ Présence en ligne & typing
- ✅ Upload d’avatars/icônes via MinIO
- ✅ Liens d’invitation
- ✅ Auth JWT + bcrypt

### ✅ Features bonus (ajouts)
- ✅ Kick de membres
- ✅ Meilleur profil (biographie + ciblage vers un serveur)
- ✅ Emoji / Unicode dans les messages
- ✅ Édition de message

---

## 🏗 Architecture Technique (vue rapide)

| Composant   | Technologie | Rôle |
|------------|------------|------|
| Frontend   | Next.js     | UI/UX |
| Backend    | Rust (Axum) | API REST + WebSocket |
| PostgreSQL | Diesel      | Utilisateurs, serveurs, membres |
| MongoDB    | Driver officiel | Messages & historique |
| MinIO (S3) | rust-s3     | Fichiers & images |

---

## 🔧 Architecture Backend (Rust) — détail

### Organisation globale
Le backend suit une **Clean Architecture** :

- **Routes** : reçoivent la requête HTTP/WS et extraient les données  
- **Services** : appliquent la logique métier (permissions, règles)  
- **Repositories** : communiquent avec la DB via des traits  
- **Models** : structures de données (DTO / schéma)

Dossier principal : [server/src](server/src)

### Flux d’une requête type
```
Client → Routes → Services → Repositories → DB
```

### Répartition des responsabilités
- **Routes** : validation basique + mapping vers les services  
- **Services** : règles métiers (ex: permissions, ownership)  
- **Repositories** : accès DB (PostgreSQL / MongoDB)  
- **WebSocket** : temps réel (présence, typing, messages)

### Pourquoi des traits ?
Les **traits** sont des “interfaces” en Rust.  
Ils décrivent **ce qu’on peut faire** sans lier le code à une base de données concrète.

- Traits de services : [server/src/services/traits.rs](server/src/services/traits.rs)  
- Traits de repositories : [server/src/repositories/traits.rs](server/src/repositories/traits.rs)

Exemple simple :
- Le service “Message” dépend d’un trait `MessageRepository`
- En prod → implémentation MongoDB  
- En tests → mock en mémoire  

Résultat : **tests rapides et sans DB**.

---

## 🧪 Tests sans base de données

Grâce aux traits, on peut injecter un **mock repository** au lieu de PostgreSQL/MongoDB.  
Cela permet des tests **stables**, **rapides** et **isolés**.

Guide complet : [server/TEST.md](server/TEST.md)

---

## 🛣 Routes (résumé)

Routes principales définies dans [server/src/routes/mod.rs](server/src/routes/mod.rs)

- **Auth & Profil** : inscription, connexion, profil, avatar  
- **Serveurs** : création, listing, édition, suppression, transfert  
- **Channels** : création, listing, modification, suppression  
- **Membres** : join/leave, rôles, kick  
- **Liens** : création et utilisation d’invitations  
- **Messages** : suppression HTTP  
- **WebSocket** : /ws (messages, typing, présence, édition)

Spécifications WebSocket : [server/src/websocket/Socket.md](server/src/websocket/Socket.md)

---

## 🗄 Schéma base de données (PostgreSQL)

Schéma réel (diagramme) : [schéma-bd-v1.svg](sch%C3%A9ma-bd-v1.svg)  
SQL source : [server/migrations/2026-01-27-150943-0000_create_initial_tables/up.sql](server/migrations/2026-01-27-150943-0000_create_initial_tables/up.sql)

| Table     | Rôle | Champs principaux |
|----------|------|------------------|
| `users`  | Comptes utilisateurs | `id`, `username`, `email`, `password`, `biography`, `avatar_url`, `created_at` |
| `servers` | Espaces de discussion | `id`, `name`, `icon_url`, `owner_id` |
| `channels` | Salons d’un serveur | `id`, `server_id`, `name` |
| `members` | Liaison user ↔ server + rôle | `server_id`, `user_id`, `role`, `joined_date` |
| `links` | Invitations | `id`, `server_id`, `code` |

> Les messages sont stockés séparément dans **MongoDB** (collection `messages`) pour optimiser l’écriture temps réel.

---

## 📦 Dépendances importantes

### Backend (Rust)
- axum : routing HTTP + WebSocket  
- tokio : runtime async  
- diesel + diesel_migrations : ORM et migrations PostgreSQL  
- mongodb : driver officiel MongoDB  
- jsonwebtoken + bcrypt : auth  
- rust-s3 : upload vers MinIO  
- serde + serde_json : (dé)serialization JSON  

Référence : [server/Cargo.toml](server/Cargo.toml)

### Frontend (Next.js)
- next + react + react-dom : base UI  
- axios : appels API  
- three + postprocessing + motion : effets/animations  
- tailwindcss + eslint : tooling et style  

Référence : [client/package.json](client/package.json)

---

## 🧱 Architecture Frontend (Next.js)

Organisation principale :

```
client/src/
├── app/            # App Router (pages)
│   ├── (public)/   # pages publiques
│   ├── login/      # page login
│   └── register/   # page register
├── components/     # composants réutilisables
├── context/        # AuthContext (état auth global)
└── services/       # appels API / helpers
```

Référence : [client/src](client/src)

---

## 📚 Docs utiles

- Spécifications WebSocket : [server/src/websocket/Socket.md](server/src/websocket/Socket.md)
- Guide des tests : [server/TEST.md](server/TEST.md)

--- 


## 🧪 Lancer les tests & voir la couverture

Un script unique permet de lancer tous les tests (frontend & backend) et de générer les rapports de couverture.

### Lancer tous les tests + coverage

```bash
./run-test.sh
```

- **Tests client** : lance les tests unitaires Next.js (`npm run test`)  
- **Tests serveur** : lance les tests Rust (`cargo test`)  
- **Coverage client** : génère un rapport de couverture (`npm run coverage`)  
- **Coverage serveur** : génère un rapport HTML avec [cargo-tarpaulin](https://github.com/xd009642/tarpaulin)

### Consulter les rapports de couverture

- **Frontend** :  
  Ouvre `client/coverage/lcov-report/index.html` dans le navigateur.

- **Backend** :  
  Ouvre `server/tarpaulin-report.html` dans le navigateur.

---

se projet à était réalisé dans le cadre du projet T-JSF-600 - RTC à l'Epitech.