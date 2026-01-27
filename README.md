# NEON ORBIT - Real Time Chat (RTC)

Ce repository contient le code source de notre application de chat en temps réel **Neon Orbit**.
Le projet est structuré en **Monorepo** et entièrement conteneurisé avec **Docker** pour garantir que tout le monde ait le même environnement de développement.

## 🏗 Architecture Technique

* **Client** : Next.js (React) - *Port 3000*
* **Server** : Rust (Axum) - *Port 8080*
* **Database 1** : PostgreSQL (Utilisateurs & Serveurs) - *Port 5432*
* **Database 2** : MongoDB (Messages & Historique) - *Port 27017*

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
```

### 4. Lancer l'application

Pour lancer l'application en une seule commande, éxecutez:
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

| Service         | URL / Accès           | Description (visualisation)                                           |
|-----------------|-----------------------|-----------------------------------------------------------------------|
| **Frontend**    | http://localhost:3000 | Interface utilisateur, ouvrir cette adresse dans votre navigateur web |
| **Backend API** | http://localhost:8080 | API REST & Websocket, ouvrir cette adresse dans votre navigateur web  |
| BDD PostgreSQL  | localhost:5432        | Utiliser un client SQL (ex HeidiSQL) ou une extension VSCode          |
| BDD MongoDB     | localhost:27017       | Utiliser un client SQL (nous conseillons Compass)                     |

Les login à vos bases de données sont ceux que vous définissez dans le *.env* .