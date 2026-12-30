#!/bin/sh
set -eu
# Installation never enrolls an account. Only restart already running instances on upgrade.
if [ "${1:-}" = configure ] && [ -d /run/systemd/system ]; then
    systemctl daemon-reload
    if [ -n "${2:-}" ]; then
        systemctl try-restart 'rhk-brave@*.service'
    fi
fi
