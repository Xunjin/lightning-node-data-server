# Multi staged docker file, basically separates the build from the runtime all of that in a single file
FROM rust:1.92.0-slim-trixie AS build

WORKDIR /app

# Good way to cache the build https://stackoverflow.com/a/58474618
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

COPY . .

ENV SQLX_OFFLINE=true
RUN cargo build --release
RUN cargo install sqlx-cli --no-default-features --features rustls,postgres

# Runtime
FROM debian:trixie-slim

RUN apt-get update && apt-get install -y \
    ca-certificates

WORKDIR /app

COPY --from=build /app/target/release/lighting-node-data-server .

CMD ["./lighting-node-data-server"]
