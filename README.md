# NEON ORBIT - Real Time Chat (RTC)

Ce repository contient le code source de notre application de chat en temps réel **Neon Orbit**.
Le projet est structuré en **Monorepo** et entièrement conteneurisé avec **Docker** pour garantir que tout le monde ait le même environnement de développement.

## 🏗 Architecture Technique

* **Client** : Next.js (React) - *Port 3000*
* **Server** : Rust (Axum) - *Port 8080*
* **Database 1** : PostgreSQL (Utilisateurs & Serveurs) - *Port 5432*
* **Database 2** : MongoDB (Messages & Historique) - *Port 27017*
* **Object Storage** : MinIO (S3-compatible) - *Port 9000 (API) & 9001 (Console)*

---

## 🚀 Installation & Démarrage

Suivez ces étapes scrupuleusement pour lancer le projet pour la première fois.

### 1. Pré-requis
Assurez-vous d'avoir installé :
* [Docker Desktop](https://www.docker.com/get-started/) (ou Docker Engine + Docker Compose)
* Git

### 2. Cloner le projet
```bash
git clone <URL_DU_REPO>
cd <NOM_DU_DOSSIER>
```

### 3. Configuration de l'environnement

Créez un fichier .env à la racine du projet (au même niveau que docker-compose.yml) en copiant l'exemple ci-dessous (changez avec vos valeurs):
```bash
# .env
POSTGRES_USER=your_user
POSTGRES_PASSWORD=your_password
POSTGRES_DB=rtc_db

MONGO_USER=your_user
MONGO_PASSWORD=your_password

MINIO_ROOT_USER=your_user
MINIO_ROOT_PASSWORD=your_password

JWT_SECRET=jwt_token_de_securiter 
```

Dans le dossier **/client**, créez un fichier .env.local et copiez dedans le contenu suivant (le même que dans le fichier .env.example du /client):
```bash
# /client/.env.local
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_MINIO_URL=http://localhost:9000
```
N'hésitez pas à changer le contenu des deux variables si vos serveurs Rust et/ou MinIO ne sont pas hebergés en local, ou s'ils ne sont pas sur les ports 8080 et 9000. 

### 4. Lancer l'application

Pour lancer l'application en une seule commande, exécutez:
```bash
docker-compose up --build
```

La première fois, cette commande va télécharger les images, compiler les dépendances Rust et installer les node_modules. Cela peut prendre quelques minutes.

### 5. Arrêter l'application

Pour arrêter les serveurs faites  *CTRL + C* dans le terminal ou :
```bash 
docker-compose down
```

Si vous souhaitez supprimer toutes les données des bases de données, faites: 
```bash
docker-compose down -v
```

## 🛠 Accès & Développement

Une fois les conteneurs lancés :

| Service              | URL / Accès           | Description (visualisation)                                           |
|----------------------|-----------------------|-----------------------------------------------------------------------|
| **Frontend**         | http://localhost:3000 | Interface utilisateur, ouvrir cette adresse dans votre navigateur web |
| **Backend API**      | http://localhost:8080 | API REST & Websocket, ouvrir cette adresse dans votre navigateur web  |
| BDD PostgreSQL       | localhost:5432        | Utiliser un client SQL (ex HeidiSQL) ou une extension VSCode          |
| BDD MongoDB          | localhost:27017       | Utiliser un client comme Compass                                      |
| **MinIO API**        | http://localhost:9000 | API S3 pour le stockage d'objets (utilisée par le serveur Rust)       |
| **MinIO Console**    | http://localhost:9001 | Interface web pour gérer les buckets et fichiers                      |

Les identifiants pour vos bases de données et MinIO sont ceux que vous définissez dans le *.env*.