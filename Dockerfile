# Multi staged docker file, basically separates the build from the runtime all of that in a single file
FROM rust:1.92.0-slim-trixie
ENV SQLX_OFFLINE=true

WORKDIR /app
RUN apt-get update && apt-get install -y \
    ca-certificates
RUN cargo install sqlx-cli --no-default-features --features rustls,postgres

COPY . .

RUN cargo build --release

CMD ["/app/target/release/lighting-node-data-server"]
