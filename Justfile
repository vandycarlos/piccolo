set dotenv-load := false

default:
    @just --list

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

build:
    cargo build --workspace --all-targets --all-features

test:
    cargo test --workspace --all-features

test-target target:
    cargo test --test {{ target }}

test-one target test:
    cargo test --test {{ target }} {{ test }}

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

miri:
    cargo +nightly miri test --workspace --tests --all-features -- --skip scripts

prlua:
    ./tests/test-prlua.sh

repl:
    cargo run --example interpreter -- --repl

check: fmt-check build test

ci: fmt-check build test miri
