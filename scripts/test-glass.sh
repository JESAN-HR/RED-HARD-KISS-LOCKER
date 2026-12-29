#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
base=$PWD/.tools/display/usr
lib=$base/lib/x86_64-linux-gnu
export PATH="$base/bin:$PATH" LD_LIBRARY_PATH="$lib:$lib/weston:${LD_LIBRARY_PATH:-}"
if [[ ${1:-x11} == kwin* && -d .tools/kwin/usr ]]; then
    base=$PWD/.tools/kwin/usr
    lib=$base/lib/x86_64-linux-gnu
    export PATH="$base/bin:$PATH" LD_LIBRARY_PATH="$lib:$lib/qt6:$LD_LIBRARY_PATH"
    export QT_PLUGIN_PATH="$lib/qt6/plugins" QML2_IMPORT_PATH="$lib/qt6/qml" XDG_DATA_DIRS="$base/share:/usr/share"
fi
mkdir -p .tools
export RHK_COMPOSITOR_LAB=1
unset WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS
xvfb-run -a -s '-screen 0 1280x880x24 -nolisten tcp +extension Composite' python3 scripts/glass-test.py "${1:-x11}"
