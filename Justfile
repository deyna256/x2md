default:
    @just --list

format:
    cargo fmt

lint:
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings

type:
    cargo check --locked --all-targets

test:
    cargo test --locked

build:
    cargo build --release --locked

ci: lint test build

package:
    cargo package --locked

publish-check:
    cargo publish --locked --registry crates-io --dry-run

publish:
    cargo publish --locked --registry crates-io
