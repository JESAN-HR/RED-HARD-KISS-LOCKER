#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
if [[ ${1:-} == glass ]]; then
    export PATH="$PWD/.tools/display/usr/bin:$PATH"
    export LD_LIBRARY_PATH="$PWD/.tools/display/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}"
    export RHK_UI_COMPOSITE=1
fi
RHK_XVFB=1 xvfb-run -a -s '-screen 0 1100x760x24 -nolisten tcp' python3 scripts/ui-test.py
