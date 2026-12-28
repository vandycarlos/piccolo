set dotenv-load := false

default:
    @just --list

fmt:
    cargo +nightly fmt --all

fmt-check:
    cargo +nightly fmt --all -- --check

build:
    cargo build --all-targets --all-features

build-all:
    cargo build --workspace --all-targets --all-features

test:
    cargo test --all-features

test-all:
    cargo test --workspace --all-features

test-target target:
    cargo test --test {{ target }}

lint:
    cargo clippy --all-targets --all-features -- -D warnings

lint-all:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

repl:
    cargo run --example interpreter -- --repl

check:
    cargo check --all-targets --all-features

check-all:
    cargo check --workspace --all-targets --all-features

ci: fmt-check check-all lint-all build-all test-all
