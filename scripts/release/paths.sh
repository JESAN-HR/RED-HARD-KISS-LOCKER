# Run from the workspace root. Prevent Cargo registry and checkout paths in shipped binaries.
. scripts/env.sh
export RUSTFLAGS="--remap-path-prefix=$HOME=/build/user --remap-path-prefix=$PWD=/build/src"
export CARGO_TARGET_DIR="$PWD/target/github-alpha"
