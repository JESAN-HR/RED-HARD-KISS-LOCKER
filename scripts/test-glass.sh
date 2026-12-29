#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
base=$PWD/.tools/display/usr
lib=$base/lib/x86_64-linux-gnu
export PATH="$base/bin:$PATH" LD_LIBRARY_PATH="$lib:$lib/weston:${LD_LIBRARY_PATH:-}"
mkdir -p .tools
export RHK_COMPOSITOR_LAB=1
unset WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS
xvfb-run -a -s '-screen 0 1280x880x24 -nolisten tcp +extension Composite' python3 scripts/glass-test.py "${1:-x11}"
