# syntax=docker/dockerfile:1

# 1. Frontend assets (Vite writes public/build)...
FROM node:24-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY public ./public
COPY resources ./resources
RUN npm run build

# 2. The release binary, with migrations compiled in...
FROM rust:1-bookworm AS binary
WORKDIR /app
ENV CARGO_BUILD_BUILD_DIR=/app/target
COPY . .
RUN cargo build --release --locked \
    && cp target/release/laravel-rust-frictionless-starter /app/server

# 3. A small runtime image: the binary plus the directories it reads at runtime...
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=binary /app/server ./app
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY storage ./storage
ENV APP_ENV=production \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000
CMD ["./app"]
