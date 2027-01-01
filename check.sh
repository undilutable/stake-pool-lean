#!/bin/sh
# Checks the proofs, then checks the Lean math against the real Rust crate.
set -eu
cd "$(dirname "$0")"
lake build
cargo build --release --locked --manifest-path difftest/Cargo.toml
v=$(mktemp)
trap 'rm -f "$v"' EXIT
difftest/target/release/difftest > "$v"
.lake/build/bin/difftest < "$v"
