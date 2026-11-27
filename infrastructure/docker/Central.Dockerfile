FROM rust:1.92 AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY central-server ./central-server
COPY edge-server ./edge-server
COPY device-server ./device-server
COPY shared-types ./shared-types
RUN cargo build --release -p central_server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/central_server /usr/local/bin/central-server
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/central-server"]
