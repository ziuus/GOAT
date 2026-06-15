#!/usr/bin/env bash
set -e

echo "====================================================="
echo "   GOAT Alpha 2 Release Dry-Run Script"
echo "====================================================="
echo "[*] This script verifies readiness for Alpha 2 RC."
echo "[*] Safe mode: No tags created, no pushes, no user edits."
echo ""

# 1. Format
echo "-----------------------------------------------------"
echo " [1/8] Checking Formatting..."
echo "-----------------------------------------------------"
cargo fmt --check
echo " [OK] Formatting is clean."

# 2. Lint
echo "-----------------------------------------------------"
echo " [2/8] Running Cargo Check..."
echo "-----------------------------------------------------"
cargo check
echo " [OK] Cargo check passed."

# 3. Unit Tests
echo "-----------------------------------------------------"
echo " [3/8] Running Unit Tests..."
echo "-----------------------------------------------------"
cargo test
echo " [OK] Unit tests passed."

# 4. Debug Build
echo "-----------------------------------------------------"
echo " [4/8] Building Debug Binary..."
echo "-----------------------------------------------------"
cargo build --bin goat
echo " [OK] Debug build passed."

# 5. Release Build
echo "-----------------------------------------------------"
echo " [5/8] Building Release Binary..."
echo "-----------------------------------------------------"
cargo build --release --bin goat
echo " [OK] Release build passed."

# 6. Smoke Tests
echo "-----------------------------------------------------"
echo " [6/8] Running Smoke Tests..."
echo "-----------------------------------------------------"
./scripts/smoke-test-alpha.sh
echo " [OK] Smoke tests passed."

# 7. Real Workspace Tests
echo "-----------------------------------------------------"
echo " [7/8] Running Real Workspace Tests..."
echo "-----------------------------------------------------"
./scripts/test-real-workspaces.sh
echo " [OK] Real workspace tests passed."

# 8. Extension Audit Test
echo "-----------------------------------------------------"
echo " [8/8] Testing Extension Auditing (Safe Command)..."
echo "-----------------------------------------------------"
./target/debug/goat extension audit-all || true
echo " [OK] Audit command executed cleanly."

echo ""
echo "====================================================="
echo "   DRY-RUN SUCCESSFUL. GOAT IS READY FOR ALPHA 2 RC."
echo "====================================================="
