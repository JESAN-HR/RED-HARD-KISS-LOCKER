#!/bin/sh
set -eu
# Installation never enrolls an account. Only restart already running instances on upgrade.
if [ "${1:-}" = configure ] && [ -d /run/systemd/system ]; then
    systemctl daemon-reload
    if [ -n "${2:-}" ]; then
        # Stop the superseded browser-only daemon. Do not expand authorization silently.
        systemctl stop 'rhk-brave@*.service' || true
        for link in /etc/systemd/system/multi-user.target.wants/rhk-brave@*.service; do
            [ -L "$link" ] || continue
            systemctl disable "${link##*/}" || true
            [ ! -L "$link" ] || unlink "$link"
        done
        systemctl try-restart 'rhk-guard@*.service' || true
    fi
fi
