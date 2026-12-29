#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
cargo fmt --all --check
cargo clippy --release --locked --offline --workspace --all-targets -- -D warnings
cargo test --release --locked --offline --workspace
cargo build --release --locked --offline --workspace
target/release/rhk demo
