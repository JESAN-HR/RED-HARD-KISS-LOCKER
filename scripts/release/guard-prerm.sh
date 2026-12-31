#!/bin/sh
set -eu
# Always allow an administrator to remove the package. Never touch user profiles.
if [ "${1:-}" = remove ]; then
    if [ -d /run/systemd/system ]; then
        systemctl stop 'rhk-guard@*.service' || true
    fi
    for link in /etc/systemd/system/multi-user.target.wants/rhk-guard@*.service; do
        [ -L "$link" ] || continue
        systemctl disable "${link##*/}" || true
    done
fi
