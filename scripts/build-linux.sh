#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
cargo build --release --offline --locked -p locker -p red-hard-kiss-locker
python3 scripts/package.py linux
