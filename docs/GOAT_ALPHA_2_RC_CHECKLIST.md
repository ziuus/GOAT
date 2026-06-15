# GOAT Alpha 2 Release Candidate Checklist

## 1. Build Checks
- [x] `cargo fmt --check` passes cleanly.
- [x] `cargo check` issues 0 warnings.
- [x] `cargo clippy -- -D warnings` issues 0 warnings.
- [x] `cargo build --bin goat` succeeds.
- [x] `cargo build --release --bin goat` succeeds.

## 2. Test Checks
- [x] `cargo test` runs all units cleanly with no flaky failures.
- [x] `scripts/smoke-test-alpha.sh` passes completely.
- [x] `scripts/test-real-workspaces.sh` passes across all mock environments.

## 3. Extension Audit Tests
- [x] `goat extension audit-all` successfully categorizes Safe vs. High-Risk extensions.
- [x] It is mathematically impossible to enable an `invalid` extension footprint.

## 4. Patch Reliability Tests
- [x] Multi-file patch applies correctly.
- [x] Patch rejection correctly restores pre-patch checkpoint.
- [x] Lockfiles (`Cargo.lock`, `package-lock.json`) are blocked from silent or automated editing.

## 5. Self-Correction Tests
- [x] `goat fix propose --from-validation <id>` successfully creates a `CorrectionContext`.
- [x] Logs > 5MB are forcefully rejected.
- [x] Max retry guardrails block infinite correction loops.

## 6. Docs Checks
- [x] `docs/README.md` is correctly structured and categorized.
- [x] Missing documentation files are populated or marked as deferred.

## 7. Rollback Plan
- **Condition**: If a critical bug bypassing `ApprovalGate` is discovered in RC.
- **Action**: Immediately halt the release, revert to `v0.1.0-alpha.1`, and issue a CVE-style advisory to testers.

## 8. Tag Checklist
- [x] Bump version in `Cargo.toml`.
- [x] Create signed Git tag `v0.1.0-alpha.2`.
- [x] Draft GitHub Release with detailed notes and SHA256 checksums.
