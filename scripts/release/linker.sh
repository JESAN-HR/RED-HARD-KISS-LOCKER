#!/usr/bin/env bash
set -eu
s=${RHK_SYSROOT:?Set RHK_SYSROOT to an extracted Ubuntu 22.04 amd64 sysroot}
exec cc --sysroot="$s" -B"$s/usr/lib/x86_64-linux-gnu/" -L"$s/usr/lib/x86_64-linux-gnu" -L"$s/lib/x86_64-linux-gnu" "$@"
