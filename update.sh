#!/usr/bin/env bash

set -euxo pipefail


if ! command -v chiptool &> /dev/null; then
    echo "chiptool could not be found. Install it with the following command:"
    echo ""
    echo "    cargo install --git https://github.com/embassy-rs/chiptool --locked"
    echo ""
    exit 1
fi

if ! command -v form &> /dev/null; then
    echo "form could not be found. Install it with the following command:"
    echo ""
    echo "    cargo install form --locked"
    echo ""
    exit 1
fi

rm -rf src/

export RUST_BACKTRACE=1
export RUST_LOG=info

chip=lpc11uxx

chiptool generate --svd svd/$chip.svd --transform transform.yaml
form -i lib.rs -o src

cargo fmt
cargo check
cargo clippy --fix
cargo doc --features rt,defmt
