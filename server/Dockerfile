# Create a Docker image for the Rust server with hot-reloading

FROM rust:1.93

WORKDIR /app

# Cargo-watch installation for hot-reloading (watch for file changes and restart the server)
RUN cargo install cargo-watch

COPY . .

CMD ["cargo", "watch", "-x", "run"]