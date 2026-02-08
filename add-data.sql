-- Active l'extension pgcrypto pour les invitations code
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1. Utilisateurs
INSERT INTO users (username, email, password, biography, avatar_url)
VALUES
('alice', 'alice@example.com', 'hashed_pw1', 'Bio de Alice', 'https://example.com/avatar1.png'),
('bob', 'bob@example.com', 'hashed_pw2', 'Bio de Bob', 'https://example.com/avatar2.png'),
('carol', 'carol@example.com', 'hashed_pw3', 'Bio de Carol', 'https://example.com/avatar3.png'),
('dave', 'dave@example.com', 'hashed_pw4', 'Bio de Dave', 'https://example.com/avatar4.png'),
('eve', 'eve@example.com', 'hashed_pw5', 'Bio de Eve', 'https://example.com/avatar5.png'),
('frank', 'frank@example.com', 'hashed_pw6', 'Bio de Frank', 'https://example.com/avatar6.png'),
('grace', 'grace@example.com', 'hashed_pw7', 'Bio de Grace', 'https://example.com/avatar7.png'),
('heidi', 'heidi@example.com', 'hashed_pw8', 'Bio de Heidi', 'https://example.com/avatar8.png'),
('ivan', 'ivan@example.com', 'hashed_pw9', 'Bio de Ivan', 'https://example.com/avatar9.png'),
('judy', 'judy@example.com', 'hashed_pw10', 'Bio de Judy', 'https://example.com/avatar10.png');

-- 2. Serveurs (chaque serveur a un owner différent)
INSERT INTO servers (name, icon_url, owner_id)
SELECT
'Serveur ' || u.username,
'https://example.com/server' || i || '.png',
u.id
FROM users u
JOIN generate_series(1, 10) AS i ON u.username = (
    CASE i
        WHEN 1 THEN 'alice'
        WHEN 2 THEN 'bob'
        WHEN 3 THEN 'carol'
        WHEN 4 THEN 'dave'
        WHEN 5 THEN 'eve'
        WHEN 6 THEN 'frank'
        WHEN 7 THEN 'grace'
        WHEN 8 THEN 'heidi'
        WHEN 9 THEN 'ivan'
        WHEN 10 THEN 'judy'
    END
);

-- 3. Channels (2 channels par serveur)
INSERT INTO channels (server_id, name)
SELECT s.id, 'général'
FROM servers s;
INSERT INTO channels (server_id, name)
SELECT s.id, 'discussion'
FROM servers s;

-- 4. Membres (chaque owner + 2 membres aléatoires par serveur)
DO $$
DECLARE
    srv RECORD;
    usr UUID;
    members UUID[];
BEGIN
    FOR srv IN SELECT id, owner_id FROM servers LOOP
        -- Owner
        INSERT INTO members (server_id, user_id, role) VALUES (srv.id, srv.owner_id, 2);
        -- 2 membres aléatoires (différents de l'owner)
        members := ARRAY(
            SELECT id FROM users WHERE id != srv.owner_id ORDER BY random() LIMIT 2
        );
        FOREACH usr IN ARRAY members LOOP
            INSERT INTO members (server_id, user_id, role) VALUES (srv.id, usr, 1);
        END LOOP;
    END LOOP;
END $$;

-- 5. Liens d'invitation (1 par serveur)
INSERT INTO links (server_id, code)
SELECT id, encode(gen_random_bytes(8), 'hex')
FROM servers;

-- 6. Associer un lien à chaque utilisateur (optionnel)
UPDATE users SET link_id = (
    SELECT id FROM links ORDER BY random() LIMIT 1
);