set dotenv-load

fmt:
    cargo fmt

lint:
    cargo clippy --all --benches --tests --examples --all-features -- -D warnings

test:
    cargo nextest run --all-features

openapi:
    EXPECTORATE=overwrite cargo test test_openapi

build:
    cargo build --all
