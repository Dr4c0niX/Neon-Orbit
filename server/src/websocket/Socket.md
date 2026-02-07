# Spécifications WebSocket - Neon Orbit

Ce document décrit le système de communication temps réel de **Neon Orbit** via WebSocket, ainsi que les endpoints HTTP associés aux messages.

---

## Vue d'ensemble

Le serveur WebSocket permet aux clients de :
- Recevoir et envoyer des messages en temps réel
- Gérer la présence des utilisateurs (qui est en ligne)
- Afficher les indicateurs de frappe
- Être notifié des modifications et suppressions de messages

**Point d'entrée WebSocket** : `ws://localhost:8080/ws`

---

## Endpoints HTTP liés aux messages

### GET /channels/{id}/messages - Historique des messages

Récupère l'historique des messages d'un channel avec pagination cursor-based. Nécessite un token JWT et que l'utilisateur soit membre du serveur.

| Query Param | Type            | Défaut | Description                          |
|-------------|-----------------|--------|--------------------------------------|
| `limit`     | integer (1-100) | 50     | Nombre max de messages               |
| `before`    | ISO 8601        | null   | Messages créés avant cette date      |

Les messages sont triés par date décroissante. Pour paginer, passer le `created_at` du dernier message comme `before`.

**Erreurs** : 401 (token manquant/invalide), 403 (non membre), 404 (channel introuvable), 500 (erreur interne)

### DELETE /messages/{id} - Supprimer un message

Supprime un message par son ID MongoDB. Seul l'auteur, un admin ou le propriétaire du serveur peut supprimer un message.

### POST /channels/{id}/messages - Envoyer un message

> **Note** : L'envoi de messages se fait exclusivement via **WebSocket** (message `send_message`), pas via HTTP. Cela permet le broadcast temps réel à tous les membres du serveur. Voir la section [Gestion des messages](#gestion-des-messages).

---

## Connexion globale

### Principe

La connexion WebSocket est **globale** : l'utilisateur se connecte une seule fois au service, s'authentifie, et est automatiquement marqué comme en ligne sur **tous les serveurs dont il est membre**. Il n'a pas besoin d'envoyer un message par serveur pour y être connecté.

Lors de l'authentification, le backend :
1. Vérifie le token JWT
2. Récupère la liste des serveurs de l'utilisateur depuis PostgreSQL
3. Enregistre l'utilisateur comme connecté globalement
4. Notifie les autres membres de chaque serveur via `user_online`
5. Envoie une `presence_list` par serveur à ce client

Si l'utilisateur rejoint ou quitte un serveur via les endpoints HTTP pendant qu'il est connecté, la présence est mise à jour dynamiquement.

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
- `presence_list` : Envoyé automatiquement pour chaque serveur de l'utilisateur (contient `server_id` et la liste des utilisateurs en ligne)
- `auth_error` : Échec d'authentification avec raison

### Exemple

```json
// Client → Serveur
{ "type": "authenticate", "token": "eyJhbGciOiJIUzI1NiIs..." }

// Serveur → Client (succès)
{ "type": "presence_list", "server_id": "...", "users": [{"user_id": "...", "username": "Bob"}] }
{ "type": "presence_list", "server_id": "...", "users": [...] }
{ "type": "authenticated", "user_id": "...", "username": "Alice" }

// Serveur → Autres membres de chaque serveur
{ "type": "user_online", "server_id": "...", "user_id": "...", "username": "Alice" }
```

---

## Présence des utilisateurs

### Principe

La présence est dérivée de la connexion globale. Un utilisateur apparaît comme "en ligne" sur un serveur si :
1. Il est connecté au WebSocket (authentifié)
2. Il est membre de ce serveur

Quand un utilisateur se **connecte** (authenticate), tous les serveurs dont il est membre reçoivent un broadcast `user_online`.

Quand un utilisateur se **déconnecte** (fermeture socket), tous ses serveurs reçoivent un broadcast `user_offline`.

### Messages disponibles

**Serveur → Client**
- `presence_list` : Liste des utilisateurs en ligne sur un serveur (envoyé à l'authentification)
- `user_online` : Broadcast quand un utilisateur se connecte
- `user_offline` : Broadcast quand un utilisateur se déconnecte

### Mise à jour dynamique

Si l'utilisateur rejoint un nouveau serveur via HTTP (`POST /servers/:id/join`) pendant qu'il est connecté au WebSocket, le backend met à jour sa liste de serveurs. Il apparaîtra alors comme en ligne sur ce nouveau serveur.

De même, s'il quitte un serveur via HTTP, il disparaît de la présence de ce serveur.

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
- `content` : Contenu du message (accepte les emojis et le unicode)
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

Le système de `join_channel` / `leave_channel` permet de signaler au serveur quel channel est actuellement actif pour l'utilisateur. Rejoindre un channel n'est **pas obligatoire** pour recevoir les messages. C'est uniquement un indicateur de contexte utilisé notamment pour la gestion du typing.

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
    ↓ Récupère les serveurs de l'utilisateur (PostgreSQL)
    ↓ Enregistre l'utilisateur globalement
    ↓
[ConnectionState] ← État local de chaque connexion WebSocket
    ├─ user_id, username
    ├─ active_channel (Option du channel actif)
    └─ self_sender (Canal mpsc pour envoyer des messages à ce client)
    ↓
[WsState] ← État global partagé entre toutes les connexions (Arc<RwLock>)
    ├─ connected_users: HashMap<user_id, ConnectedUser>
    │   └─ ConnectedUser { user_id, username, server_ids, sender }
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

- **Utilisateurs connectés** : `HashMap<Uuid, ConnectedUser>` — chaque utilisateur connecté est enregistré avec sa liste de serveurs (`server_ids`). La présence par serveur est dérivée en filtrant les utilisateurs connectés qui ont le `server_id` dans leur liste.

- **Indicateurs de frappe** : `HashMap<Uuid, HashSet<Uuid>>` associant chaque `channel_id` à un `HashSet` des `user_id` en train de taper

- **Message Repository** : Référence vers l'implémentation MongoDB pour la persistance des messages

#### ConnectedUser

Structure représentant un utilisateur connecté globalement :

- `user_id: Uuid` : ID de l'utilisateur
- `username: String` : Nom d'affichage
- `server_ids: Vec<Uuid>` : Liste des serveurs dont il est membre (chargée depuis PostgreSQL à l'authentification, mise à jour dynamiquement)
- `sender: mpsc::UnboundedSender<ServerMessage>` : Canal pour envoyer des messages à ce client

#### ConnectionState (État par connexion)

Chaque connexion WebSocket possède son propre état non-partagé :

- `user_id` et `username` : Définis après authentification
- `active_channel` : Channel actuellement actif (Option)
- `self_sender` : Canal `mpsc::UnboundedSender` pour envoyer des messages uniquement à cette connexion

#### Système de broadcast

Le serveur utilise un seul type de canal : **mpsc::unbounded** pour chaque client. Pour broadcaster un message à tous les membres d'un serveur, le système itère sur les `ConnectedUser` et envoie le message à ceux dont `server_ids` contient le `server_id` cible.

### Nettoyage automatique

À la déconnexion d'un client (fermeture socket, timeout, erreur réseau) :

1. L'utilisateur est retiré de la map globale `connected_users` (via `cleanup_user`)
2. Tous les indicateurs de frappe de cet utilisateur sont effacés
3. Un broadcast `user_offline` est envoyé aux membres de chaque serveur dont il était membre
4. La tâche d'envoi (send_task) est arrêtée

### Vérifications de sécurité

Toutes les opérations critiques effectuent des vérifications via PostgreSQL :

- **authenticate** : Vérifie le token JWT et charge la liste des serveurs de l'utilisateur
- **send_message** : Vérifie que le channel existe et que l'utilisateur est membre du serveur
- **edit_message** : Vérifie que l'utilisateur est l'auteur
- **delete_message** : Vérifie que l'utilisateur est auteur, admin ou owner

Les broadcasts sont **isolés par serveur** : seuls les utilisateurs connectés dont la liste `server_ids` contient le serveur cible reçoivent le message.

---

## Exemple de séquence complète

```
1. Connexion WebSocket
   Client → ws://localhost:8080/ws

2. Authentification (connexion globale automatique)
   Client → Serveur : { "type": "authenticate", "token": "..." }
   Serveur → Client : { "type": "presence_list", "server_id": "serv1", "users": [...] }
   Serveur → Client : { "type": "presence_list", "server_id": "serv2", "users": [...] }
   Serveur → Client : { "type": "authenticated", "user_id": "...", "username": "Alice" }
   Serveur → Autres : { "type": "user_online", "server_id": "serv1", ... } (pour chaque serveur)

3. Focus sur un channel
   Client → Serveur : { "type": "join_channel", "channel_id": "..." }
   Serveur → Client : { "type": "joined_channel", "channel_id": "..." }

4. Envoyer un message
   Client → Serveur : { "type": "send_message", "channel_id": "...", "content": "Salut !" }
   Serveur → Tous les membres du serveur : { "type": "new_message", "message": {...} }

5. Déconnexion
   [Client ferme la connexion]
   Serveur → Autres : { "type": "user_offline", "server_id": "serv1", "user_id": "..." }
   Serveur → Autres : { "type": "user_offline", "server_id": "serv2", "user_id": "..." }
```

---

## Références

**Code source** : `server/src/websocket/`
- `messages.rs` : Définitions des types de messages (ClientMessage, ServerMessage, MessageDto)
- `handler.rs` : Logique de traitement des messages et handlers
- `state.rs` : Gestion de l'état global (WsState, ConnectedUser)
- `connection.rs` : État de chaque connexion (ConnectionState)

**Tests** : `server/src/websocket/tests_mock_socket.rs`, `server/src/websocket/tests_mock_general.rs`

**Route HTTP** : `server/src/routes/ws.rs`

---

## Sécurité

### Vérifications effectuées

- **Authentification JWT** : Obligatoire pour toutes les actions (sauf authenticate/ping)
- **Chargement des serveurs** : La liste des serveurs est récupérée depuis PostgreSQL à l'authentification, garantissant que l'utilisateur ne reçoit que les messages de ses serveurs
- **Permissions de suppression** : Seuls auteur, admin ou owner peuvent supprimer un message
- **Permissions de modification** : Seul l'auteur peut modifier son message
- **Isolation des serveurs** : Les broadcasts sont filtré par `server_ids` — un utilisateur ne reçoit que les messages des serveurs dont il est membre
- **Mise à jour dynamique** : Si un utilisateur rejoint/quitte un serveur via HTTP, sa liste est mise à jour en temps réel via `add_server_to_user` / `remove_server_from_user`

---