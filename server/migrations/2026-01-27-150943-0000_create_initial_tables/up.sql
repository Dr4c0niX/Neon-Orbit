-- 1. Table users
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(30) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    password VARCHAR(255) NOT NULL,
    biography TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    avatar_url VARCHAR(255)
);

-- 2. Table servers
CREATE TABLE servers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(30) NOT NULL,
    icon_url VARCHAR(255),
    -- Server owner (user id)
    owner_id UUID NOT NULL,
    CONSTRAINT fk_server_owner FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE
);

-- 3. Table channels
CREATE TABLE channels (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    server_id UUID NOT NULL,
    name VARCHAR(30) NOT NULL,
    CONSTRAINT fk_channel_server FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
);

-- 4. Table members
-- Table de liaison User <-> Server
CREATE TABLE members (
    server_id UUID NOT NULL,
    user_id UUID NOT NULL,
    -- Role: int (admin/member/owner selon ton schéma)
    role INTEGER NOT NULL DEFAULT 0, 
    joined_date TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    PRIMARY KEY (server_id, user_id),
    CONSTRAINT fk_member_server FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE,
    CONSTRAINT fk_member_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- 5. Table links (Invitations)
CREATE TABLE links (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    server_id UUID NOT NULL,
    creation_date TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    duration INTEGER NOT NULL,

    CONSTRAINT fk_link_server FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
);

-- link_id à users (après que links existe)
ALTER TABLE users ADD COLUMN link_id UUID;
ALTER TABLE users ADD CONSTRAINT fk_user_link FOREIGN KEY (link_id) REFERENCES links(id) ON DELETE SET NULL;