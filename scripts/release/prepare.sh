#!/usr/bin/env bash
set -euo pipefail
. scripts/env.sh
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
mkdir -p "$a"
python3 scripts/release/notices.py "$a/RUST-NOTICES.txt"
python3 scripts/release/resources.py
