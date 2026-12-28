set dotenv-load := false

default:
    @just --list

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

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

test-one target test:
    cargo test --test {{ target }} {{ test }}

lint:
    cargo clippy --all-targets --all-features -- -D warnings

lint-all:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

prlua:
    ./tests/test-prlua.sh

repl:
    cargo run --example interpreter -- --repl

check: fmt-check build test

ci: fmt-check build-all lint-all test-all
