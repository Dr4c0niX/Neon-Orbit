# Spécifications WebSocket - Neon Orbit

Ce document décrit le système de communication temps réel de **Neon Orbit** via WebSocket.

---

## Vue d'ensemble

Le serveur WebSocket permet aux clients de :
- Recevoir et envoyer des messages en temps réel
- Gérer la présence des utilisateurs (qui est en ligne)
- Afficher les indicateurs de frappe
- Être notifié des modifications et suppressions de messages

**Point d'entrée** : `ws://localhost:8080/ws`

---

## Authentification

### Processus d'authentification

Après l'établissement de la connexion WebSocket, le client doit obligatoirement s'authentifier en envoyant un message `authenticate` contenant un token JWT valide obtenu via l'endpoint HTTP `POST /auth/login`.

**Tous les messages nécessitent une authentification préalable**, à l'exception de `authenticate` et `ping`.

### Messages disponibles

**Client → Serveur**
- `authenticate` : Authentification initiale avec token JWT

**Serveur → Client**
- `authenticated` : Confirmation d'authentification réussie (retourne `user_id` et `username`)
- `auth_error` : Échec d'authentification avec raison

---

## Gestion des serveurs

### Principe

Pour recevoir les messages d'un serveur, l'utilisateur doit explicitement le "rejoindre" via un message `join_server`. Le serveur vérifie que l'utilisateur est bien membre avant d'autoriser la connexion.

### Messages disponibles

**Client → Serveur**
- `join_server` : Rejoindre un serveur (nécessite `server_id`)
- `leave_server` : Quitter un serveur (nécessite `server_id`)

**Serveur → Client**
- `joined_server` : Confirmation de rejoindre un serveur
- `presence_list` : Liste des utilisateurs actuellement en ligne sur le serveur
- `left_server` : Confirmation de quitter un serveur
- `user_online` : Broadcast indiquant qu'un utilisateur s'est connecté (envoyé à tous les membres)
- `user_offline` : Broadcast indiquant qu'un utilisateur s'est déconnecté (envoyé à tous les membres)

### Vérifications effectuées

Le serveur vérifie systématiquement via PostgreSQL que l'utilisateur est bien membre du serveur avant d'autoriser le `join_server`. En cas d'échec, une erreur `not_member` est retournée.

---

## Gestion des messages

### Envoyer un message

Les messages sont envoyés dans un channel spécifique via `send_message`. Le message est sauvegardé dans MongoDB et broadcasté à tous les membres du serveur contenant ce channel.

**Note importante** : Les fichiers doivent être uploadés préalablement via l'endpoint HTTP `POST /upload`. Le WebSocket accepte uniquement les URLs de fichiers déjà disponibles via le champ optionnel `attachment_urls`.

### Modifier un message

Seul l'auteur du message peut le modifier via `edit_message`. La modification met à jour le champ `updated_at` et est broadcastée à tous les membres du serveur.

### Supprimer un message

Un message peut être supprimé par :
- L'auteur du message
- Les administrateurs du serveur (role `ROLE_ADMIN`)
- Le propriétaire du serveur (role `ROLE_OWNER`)

La suppression est broadcastée via `message_deleted` contenant l'ID du message et du channel.

### Messages disponibles

**Client → Serveur**
- `send_message` : Envoyer un nouveau message (nécessite `channel_id`, `content`, optionnel `attachment_urls`)
- `edit_message` : Modifier un message existant (nécessite `message_id`, `content`)
- `delete_message` : Supprimer un message (nécessite `message_id`)

**Serveur → Client (Broadcasts)**
- `new_message` : Nouveau message dans un channel (contient l'objet `MessageDto` complet)
- `message_updated` : Message modifié (contient l'objet `MessageDto` mis à jour)
- `message_deleted` : Message supprimé (contient `channel_id` et `message_id`)

### Structure MessageDto

Tous les messages broadcastés contiennent les champs suivants :
- `id` : ID MongoDB (ObjectId en string)
- `channel_id` : UUID du channel
- `server_id` : UUID du serveur (dénormalisé)
- `user_id` : UUID de l'auteur
- `username` : Nom de l'auteur (dénormalisé)
- `content` : Contenu du message (accèpte les emojis et le unicode)
- `attachment_urls` : Liste des URLs de fichiers (peut être vide)
- `created_at` : Date de création (ISO 8601)
- `updated_at` : Date de modification (ISO 8601, null si jamais modifié)

---

## Indicateurs de frappe (Typing)

### Principe

Le système de typing permet d'afficher en temps réel quand un utilisateur est en train d'écrire dans un channel. L'indicateur est automatiquement retiré lors de l'envoi d'un message.

**Recommandation frontend** : Envoyer `start_typing` uniquement lors du premier caractère tapé, puis ignorer les événements suivants pendant 2-3 secondes pour éviter le spam réseau.

### Messages disponibles

**Client → Serveur**
- `start_typing` : Indiquer que l'utilisateur commence à taper (nécessite `channel_id`)
- `stop_typing` : Indiquer que l'utilisateur a arrêté de taper (nécessite `channel_id`)

**Serveur → Client (Broadcasts)**
- `user_typing` : Un utilisateur tape dans un channel (contient `channel_id`, `user_id`, `username`)
- `user_stopped_typing` : Un utilisateur a arrêté de taper (contient `channel_id`, `user_id`)

---

## Gestion des channels

### Principe

Le système de `join_channel` / `leave_channel` permet de signaler au serveur quel channel est actuellement actif pour l'utilisateur. Contrairement à `join_server`, rejoindre un channel n'est **pas obligatoire** pour recevoir les messages. C'est uniquement un indicateur de contexte utilisé notamment pour la gestion du typing.

### Messages disponibles

**Client → Serveur**
- `join_channel` : Définir le channel actif (nécessite `channel_id`)
- `leave_channel` : Retirer le channel actif (nécessite `channel_id`)

**Serveur → Client**
- `joined_channel` : Confirmation de focus sur un channel
- `left_channel` : Confirmation de quitter le focus d'un channel

---

## Gestion des erreurs

Tous les messages d'erreur suivent le format standardisé avec un champ `type: "error"`, un `code` et un `message` descriptif.

### Codes d'erreur

| Code                 | Description                                    |
|----------------------|------------------------------------------------|
| `not_authenticated`  | Le client doit s'authentifier avec un token    |
| `invalid_token`      | Le token JWT est invalide ou expiré            |
| `not_member`         | L'utilisateur n'est pas membre du serveur      |
| `not_authorized`     | L'utilisateur n'a pas les permissions requises |
| `channel_not_found`  | Le channel demandé n'existe pas                |
| `server_not_found`   | Le serveur demandé n'existe pas                |
| `message_not_found`  | Le message demandé n'existe pas                |
| `invalid_message`    | Le message JSON est malformé                   |
| `internal_error`     | Erreur serveur interne                         |

---

## Keep-Alive (Ping/Pong)

Le client peut envoyer un message `ping` pour maintenir la connexion active. Le serveur répond immédiatement avec `pong`.

---

## Architecture technique

### Flux de données

```
Client WebSocket
    ↓
[Authentification JWT via JwtService]
    ↓
[ConnectionState] ← État local de chaque connexion WebSocket
    ├─ user_id, username
    ├─ joined_servers (HashSet des serveurs rejoints)
    ├─ active_channel (Option du channel actif)
    └─ self_sender (Canal mpsc pour envoyer des messages à ce client)
    ↓
[WsState] ← État global partagé entre toutes les connexions (Arc<RwLock>)
    ├─ servers: HashMap<server_id, ServerPresence>
    │   └─ ServerPresence { users, broadcast_channel }
    ├─ typing: HashMap<channel_id, HashSet<user_id>>
    └─ message_repo: Arc<dyn MessageRepository>
    ↓
[Bases de données]
    ├─ PostgreSQL (via Diesel) : Vérifications members, channels, servers
    └─ MongoDB (via repository trait) : Messages, historique
```

### Composants principaux

#### WsState (État global)

Géré en mémoire (RAM) et partagé entre toutes les connexions via `Arc<WsState>`. Contient :

- **Présence par serveur** : Pour chaque `server_id`, maintient un `ServerPresence` qui stocke :
  - Une `HashMap` des utilisateurs connectés (`user_id → ConnectedUser`)
  - Un canal `broadcast::Sender` pour diffuser les messages à tous les membres
  
- **Indicateurs de frappe** : HashMap associant chaque `channel_id` à un `HashSet` des `user_id` en train de taper

- **Message Repository** : Référence vers l'implémentation MongoDB pour la persistance des messages

#### ConnectionState (État par connexion)

Chaque connexion WebSocket possède son propre état non-partagé :

- `user_id` et `username` : Définis après authentification
- `joined_servers` : HashSet des serveurs que cette connexion a rejoint
- `active_channel` : Channel actuellement actif (Option)
- `self_sender` : Canal mpsc::UnboundedSender pour envoyer des messages uniquement à cette connexion

#### ServerPresence

Structure représentant l'état d'un serveur :

- `users: HashMap<Uuid, ConnectedUser>` : Tous les utilisateurs actuellement connectés
- `tx: broadcast::Sender<ServerMessage>` : Canal pour broadcaster aux membres
- Chaque utilisateur possède un `broadcast::Receiver` pour écouter les messages du serveur

#### Système de broadcast

Le serveur utilise deux types de canaux Tokio :

1. **broadcast** : Pour diffuser un message à tous les membres d'un serveur (1-to-many)
2. **mpsc::unbounded** : Pour envoyer un message à un client spécifique (1-to-1)

### Nettoyage automatique

À la déconnexion d'un client (fermeture socket, timeout, erreur réseau) :

1. L'utilisateur est retiré de tous les serveurs rejoints (via `cleanup_connection`)
2. Tous les indicateurs de frappe de cet utilisateur sont effacés
3. Un broadcast `user_offline` est envoyé aux membres de chaque serveur concerné
4. La tâche d'envoi (send_task) est arrêtée

### Vérifications de sécurité

Toutes les opérations critiques effectuent des vérifications via PostgreSQL :

- **join_server** : Vérifie l'appartenance via `MemberRepository::find_by_server_and_user`
- **send_message** : Vérifie que le channel existe et que l'utilisateur est membre du serveur
- **edit_message** : Vérifie que l'utilisateur est l'auteur
- **delete_message** : Vérifie que l'utilisateur est auteur, admin ou owner

Les broadcasts sont **automatiquement isolés** par serveur grâce au système de `ServerPresence`.

---

## Exemple de séquence complète

```
1. Connexion WebSocket
   Client → ws://localhost:8080/ws

2. Authentification
   Client → Serveur : { "type": "authenticate", "token": "..." }
   Serveur → Client : { "type": "authenticated", "user_id": "...", "username": "Alice" }

3. Rejoindre un serveur
   Client → Serveur : { "type": "join_server", "server_id": "..." }
   Serveur → Client : { "type": "joined_server", "server_id": "..." }
   Serveur → Client : { "type": "presence_list", "users": [...] }
   Serveur → Autres : { "type": "user_online", "username": "Alice", ... }

4. Envoyer un message
   Client → Serveur : { "type": "send_message", "channel_id": "...", "content": "Salut !" }
   Serveur → Tous   : { "type": "new_message", "message": {...} }

5. Déconnexion
   [Client ferme la connexion]
   Serveur → Autres : { "type": "user_offline", "user_id": "..." }
```

---

## Références

**Code source** : `server/src/websocket/`
- `messages.rs` : Définitions des types de messages (ClientMessage, ServerMessage, MessageDto)
- `handler.rs` : Logique de traitement des messages et handlers
- `state.rs` : Gestion de l'état global (WsState, ServerPresence)
- `connection.rs` : État de chaque connexion (ConnectionState)

**Tests** : `server/src/websocket/tests.rs`

**Route HTTP** : `server/src/routes/ws.rs`

---

## Sécurité

### Vérifications effectuées

- **Authentification JWT** : Obligatoire pour toutes les actions (sauf authenticate/ping)
- **Vérification membership** : Impossible de rejoindre un serveur sans être membre (vérification PostgreSQL)
- **Permissions de suppression** : Seuls auteur, admin ou owner peuvent supprimer un message
- **Permissions de modification** : Seul l'auteur peut modifier son message
- **Isolation des serveurs** : Les broadcasts sont automatiquement limités aux membres du serveur concerné via le système de ServerPresence

---