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

FROM node:22-bookworm AS node-build

FROM rust:bookworm AS cargo-build

COPY --from=node-build /usr/local /usr/local

RUN apt-get update && apt-get install -y \
    build-essential \
    ca-certificates \
    pkg-config \
    --no-install-recommends \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/haas-stats

COPY . .

ARG BUILD_MODE=debug

RUN if [ "$BUILD_MODE" = "release" ]; then \
        cargo build --release; \
    else \
        cargo build; \
    fi

# ------------------------------------------------------------------------------
# Final Stage
# ------------------------------------------------------------------------------

FROM app-base

ARG BUILD_MODE=debug

ENV HAAS_STATS_BIND_ADDRESS=0.0.0.0:8080 \
    HAAS_PORT=8082

WORKDIR /app

COPY --from=cargo-build /usr/src/haas-stats/target/${BUILD_MODE}/haas-stats /usr/bin/haas-stats

EXPOSE 8080

CMD ["haas-stats"]
