# --- Stage 1: Compilación (Igual que antes) ---
FROM rust:1.96-slim AS builder
WORKDIR /usr/src/app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -f target/release/deps/rust_telegram_bot*

COPY src ./src
RUN cargo build --release

# --- Stage 2: Imagen Final con Distroless ---
# Usamos "cc" porque incluye glibc y los certificados SSL necesarios para HTTPS
FROM gcr.io/distroless/cc-debian12
WORKDIR /app

# Copiamos el binario desde el builder
COPY --from=builder /usr/src/app/target/release/rust-telegram-bot .

# Exponemos el puerto de forma informativa
EXPOSE 3000

# Comando de ejecución
CMD ["./rust-telegram-bot"]