FROM rust:1.92 AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY central-server ./central-server
COPY edge-server ./edge-server
COPY device-server ./device-server
COPY shared-types ./shared-types
RUN cargo build --release -p edge_server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/edge_server /usr/local/bin/edge-server
EXPOSE 8081
ENTRYPOINT ["/usr/local/bin/edge-server"]
