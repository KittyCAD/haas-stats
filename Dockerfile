# ------------------------------------------------------------------------------
# App Base Stage
# ------------------------------------------------------------------------------
FROM debian:bookworm AS app-base

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    ca-certificates \
    --no-install-recommends \
    && rm -rf /var/lib/apt/lists/*

# ------------------------------------------------------------------------------
# Cargo Build Stage
# ------------------------------------------------------------------------------

FROM node:25-bookworm AS node-build

FROM rust:bookworm AS cargo-build

COPY --from=node-build /usr/local /usr/local

RUN apt-get update && apt-get install -y \
    build-essential \
    ca-certificates \
    pkg-config \
    --no-install-recommends \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/haas-stats

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY app ./app
COPY haas-stats/ui ./haas-stats/ui

ARG BUILD_MODE=debug

RUN if [ "$BUILD_MODE" = "release" ]; then \
        cargo build --locked --release; \
    else \
        cargo build --locked; \
    fi

# ------------------------------------------------------------------------------
# Final Stage
# ------------------------------------------------------------------------------

FROM app-base

ARG BUILD_MODE=debug
ARG APP_VERSION=dev
LABEL org.opencontainers.image.title="Haas Stats" \
      org.opencontainers.image.source="https://github.com/KittyCAD/haas-stats" \
      org.opencontainers.image.licenses="MIT" \
      io.hass.name="Haas Stats" \
      io.hass.version="${APP_VERSION}" \
      io.hass.type="app" \
      io.hass.arch="aarch64|amd64"

ENV HAAS_STATS_BIND_ADDRESS=0.0.0.0:8080 \
    HAAS_STATS_LEGACY_API=false \
    HAAS_PORT=8082 \
    XDG_CACHE_HOME=/data/cache

RUN apt-get update \
    && apt-get install -y --no-install-recommends gosu python3 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 haas-stats \
    && useradd --uid 10001 --gid haas-stats --no-create-home --shell /usr/sbin/nologin haas-stats \
    && install -d -m 0700 -o haas-stats -g haas-stats /data

WORKDIR /data

COPY --from=cargo-build /usr/src/haas-stats/target/${BUILD_MODE}/haas-stats /usr/bin/haas-stats
COPY scripts/app-entrypoint.py /usr/local/lib/haas-stats/app-entrypoint.py
COPY LICENSE /usr/share/doc/haas-stats/LICENSE

EXPOSE 8080

ENTRYPOINT ["/usr/bin/python3", "/usr/local/lib/haas-stats/app-entrypoint.py"]
