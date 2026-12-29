#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
RHK_XVFB=1 xvfb-run -a -s '-screen 0 1100x760x24 -nolisten tcp' python3 scripts/ui-test.py
