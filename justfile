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

openapi:
    EXPECTORATE=overwrite cargo test test_openapi

build:
    cargo build --all
