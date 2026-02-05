// @generated automatically by Diesel CLI.

diesel::table! {
    channels (id) {
        id -> Uuid,
        server_id -> Uuid,
        #[max_length = 30]
        name -> Varchar,
    }
}

diesel::table! {
    links (id) {
        id -> Uuid,
        server_id -> Uuid,
        creation_date -> Timestamptz,
        duration -> Int4,
    }
}

diesel::table! {
    members (server_id, user_id) {
        server_id -> Uuid,
        user_id -> Uuid,
        role -> Int4,
        joined_date -> Timestamptz,
    }
}

diesel::table! {
    servers (id) {
        id -> Uuid,
        #[max_length = 30]
        name -> Varchar,
        #[max_length = 255]
        icon_url -> Nullable<Varchar>,
        owner_id -> Uuid,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        #[max_length = 30]
        username -> Varchar,
        #[max_length = 255]
        email -> Varchar,
        #[max_length = 255]
        password -> Varchar,
        biography -> Nullable<Text>,
        created_at -> Timestamptz,
        #[max_length = 255]
        avatar_url -> Nullable<Varchar>,
        link_id -> Nullable<Uuid>,
    }
}

diesel::joinable!(channels -> servers (server_id));
diesel::joinable!(links -> servers (server_id));
diesel::joinable!(members -> servers (server_id));
diesel::joinable!(members -> users (user_id));
diesel::joinable!(servers -> users (owner_id));
diesel::joinable!(users -> links (link_id));

diesel::allow_tables_to_appear_in_same_query!(channels, links, members, servers, users,);
