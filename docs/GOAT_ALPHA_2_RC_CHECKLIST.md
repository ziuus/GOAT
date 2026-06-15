# GOAT Alpha 2 Release Candidate Checklist

## 1. Build Checks
- [ ] `cargo fmt --check` passes cleanly.
- [ ] `cargo check` issues 0 warnings.
- [ ] `cargo clippy -- -D warnings` issues 0 warnings.
- [ ] `cargo build --bin goat` succeeds.
- [ ] `cargo build --release --bin goat` succeeds.

## 2. Test Checks
- [ ] `cargo test` runs all units cleanly with no flaky failures.
- [ ] `scripts/smoke-test-alpha.sh` passes completely.
- [ ] `scripts/test-real-workspaces.sh` passes across all mock environments.

## 3. Extension Audit Tests
- [ ] `goat extension audit-all` successfully categorizes Safe vs. High-Risk extensions.
- [ ] It is mathematically impossible to enable an `invalid` extension footprint.

## 4. Patch Reliability Tests
- [ ] Multi-file patch applies correctly.
- [ ] Patch rejection correctly restores pre-patch checkpoint.
- [ ] Lockfiles (`Cargo.lock`, `package-lock.json`) are blocked from silent or automated editing.

## 5. Self-Correction Tests
- [ ] `goat fix propose --from-validation <id>` successfully creates a `CorrectionContext`.
- [ ] Logs > 5MB are forcefully rejected.
- [ ] Max retry guardrails block infinite correction loops.

## 6. Docs Checks
- [ ] `docs/README.md` is correctly structured and categorized.
- [ ] Missing documentation files are populated or marked as deferred.

## 7. Rollback Plan
- **Condition**: If a critical bug bypassing `ApprovalGate` is discovered in RC.
- **Action**: Immediately halt the release, revert to `v0.1.0-alpha.1`, and issue a CVE-style advisory to testers.

## 8. Tag Checklist
- [ ] Bump version in `Cargo.toml`.
- [ ] Create signed Git tag `v0.1.0-alpha.2`.
- [ ] Draft GitHub Release with detailed notes and SHA256 checksums.
