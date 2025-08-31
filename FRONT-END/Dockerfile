# syntax=docker/dockerfile:1
FROM rust:1.89 AS chef 
# We only pay the installation cost once, 
# it will be cached from the second build onwards
RUN cargo install cargo-chef
RUN cargo install sqlx-cli
RUN cargo install --locked cargo-leptos
RUN rustup target add wasm32-unknown-unknown
WORKDIR /app

FROM chef AS planner
COPY . . 
RUN cargo chef prepare  --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this is the caching Docker layer!
RUN cargo chef cook --release --recipe-path recipe.json
# Build application
COPY . .
RUN cargo leptos build --release -vv


FROM debian:bookworm-slim 
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends openssl ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/site ./target/site
COPY --from=builder /app/target/release/jmx_asset_checker_fe ./
COPY --from=builder /app/Cargo.toml ./
EXPOSE 3000
CMD ["./jmx_asset_checker_fe"]







