# syntax=docker/dockerfile:1
FROM rust:1.89 AS chef 
# We only pay the installation cost once, 
# it will be cached from the second build onwards
RUN cargo install cargo-chef
RUN cargo install sqlx-cli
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
RUN cargo build --release
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends libssl-dev pkg-config ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder app/target/release/jmx_asset_checker ./
COPY --from=builder /usr/local/cargo/bin/sqlx ./
EXPOSE 8080
CMD ["./jmx_asset_checker"]







