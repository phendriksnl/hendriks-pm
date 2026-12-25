#!/usr/bin/env bash
# Bouwt hendriks.pm in dist/: flex.wasm (Rust → WebAssembly) en daarna alle pagina's (bouw, Rust).
# Uitrollen: ./rol-uit.sh (doelen uit deploy.env, zie deploy.env.example)
set -euo pipefail
cd "$(dirname "$0")"
cargo test -q -p flex
cargo build -q --release -p flex --target wasm32-unknown-unknown
rm -rf dist && mkdir -p dist
cp target/wasm32-unknown-unknown/release/flex.wasm dist/flex.wasm
command -v wasm-opt >/dev/null && wasm-opt -Oz dist/flex.wasm -o dist/flex.wasm || true
export BOUW_TIJD="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
export BOUW_COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo geen)$(git diff --quiet 2>/dev/null || echo '+wijzigingen')"
export BOUW_RUSTC="$(rustc --version | cut -d' ' -f2)"
cargo run -q --release -p bouw -- .
