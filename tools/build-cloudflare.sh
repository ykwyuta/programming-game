#!/usr/bin/env bash
set -euo pipefail

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
    installer=$(mktemp)
    trap 'rm -f "$installer"' EXIT
    curl --fail --silent --show-error --location --proto '=https' \
        https://sh.rustup.rs --output "$installer"
    sh "$installer" -y --profile minimal --default-toolchain none --no-modify-path
fi

toolchain=1.92.0
rustup toolchain install "$toolchain" --profile minimal
RUSTUP_TOOLCHAIN="$toolchain" node tools/build-web.mjs
