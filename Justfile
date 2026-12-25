examples:
    cargo selector

bacon:
    bacon clippy-all

check:
    cargo check --workspace

build:
    cargo build --workspace

build-release:
    cargo build --workspace --release

clippy:
    cargo clippy --workspace --all

test:
    cargo test --workspace --all
