# Source from the repository root. Normal installations use PATH as-is.
if [ -x "$PWD/.tools/cargo/bin/cargo" ]; then
    export CARGO_HOME="$PWD/.tools/cargo" RUSTUP_HOME="$PWD/.tools/rustup"
    export PATH="$PWD/.tools/bin:$CARGO_HOME/bin:$PWD/.tools/ubuntu/usr/bin:$PATH"
    export LD_LIBRARY_PATH="$PWD/.tools/ubuntu/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
