set dotenv-load

fmt:
    cargo fmt

ts-export:
    cargo test --features ts-rs-export ts_export

app-check:
    npm --prefix app run check

app-lint:
    npm --prefix app run lint

app-build:
    npm --prefix app run build

storybook:
    npm --prefix app run storybook

storybook-check:
    npm --prefix app run storybook:check

serve bind="127.0.0.1:8080":
    cargo run -- --bind-address {{bind}}

lint:
    npm --prefix app run lint
    cargo clippy --all --benches --tests --examples --all-features -- -D warnings

test:
    cargo nextest run --all-features

ha-bundle:
    uv run --frozen python scripts/build-integration.py --install-test-helper

ha-test: ha-bundle build
    uv run --frozen pytest

ha-check:
    uv run --frozen python scripts/check-release.py
    uv run --frozen ruff check custom_components/haas_stats tests_ha tests_frontend scripts
    actionlint

openapi:
    EXPECTORATE=overwrite cargo test test_openapi

build:
    cargo build --all
