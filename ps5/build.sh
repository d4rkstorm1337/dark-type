#!/usr/bin/env bash
# Compile VOID LANCE pour PS5 (payload ELF exécutable par un loader homebrew).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo +nightly build --release --features ps5 --config ps5/cargo-config.toml "$@"
