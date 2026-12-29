#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
if command -v cargo >/dev/null; then
    exec cargo run --release --offline --locked -q -p locker --bin rhk -- demo
fi
exec ./target/release/rhk demo
