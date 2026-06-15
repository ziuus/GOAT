#!/bin/bash
set -e
echo "Running fmt..."
cargo fmt
echo "Running check..."
cargo check
echo "Running build..."
cargo build --bin goat
echo "Running release build..."
cargo build --release --bin goat
echo "Running smoke tests..."
bash scripts/smoke-test-alpha.sh
echo "Running real workspace tests..."
bash scripts/test-real-workspaces.sh
echo "All checks passed!"
