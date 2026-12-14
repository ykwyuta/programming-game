#!/usr/bin/env bash
set -euo pipefail

if ! command -v rustup >/dev/null 2>&1; then
    installer=$(mktemp)
    trap 'rm -f "$installer"' EXIT
    curl --fail --silent --show-error --location --proto '=https' \
        https://sh.rustup.rs --output "$installer"
    sh "$installer" -y --profile minimal --default-toolchain none --no-modify-path
fi

rustup toolchain install "$1" --profile minimal
