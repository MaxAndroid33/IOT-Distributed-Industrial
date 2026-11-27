FROM rust:1.92 AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY central-server ./central-server
COPY edge-server ./edge-server
COPY device-server ./device-server
COPY shared-types ./shared-types
RUN cargo build --release -p device_server

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system app \
    && useradd --system --gid app --no-create-home app
COPY --from=build --chown=app:app /app/target/release/device_server /usr/local/bin/device-server
USER app
EXPOSE 8082
ENTRYPOINT ["/usr/local/bin/device-server"]
