# GOAT Alpha 2 Scope

## Current Alpha 1 State
- Robust `ApprovalGate` pipeline enforcing fail-closed safety.
- Complete `ExtensionRegistry` and `CapabilityRegistry` with deterministic footprints.
- Basic Self-Correction available via `goat fix propose`.
- Foundational `patch` and `checkpoint` workflows.
- Terminal-native UI and TUI base components.
- Migration paths mapped out for users of alternative agents (Cursor, Aider, Claude Code, etc.).

## What Alpha 2 Should Include
- **Self-Correction UX Stabilization**: Make `goat fix propose` seamlessly integrate with the Builder Agent.
- **Rollback / Checkpoint Deep QA**: Ensure multi-file patch rollbacks are mathematically deterministic and safe under edge cases.
- **Real Workspace Hardening**: Expand testing beyond `*_mini` mock repos into larger Rust/Node/Python apps.
- **Dashboard / TUI Polish**: Improve read-only status surfaces for system monitoring.
- **Extension Audit Polish**: Improve interactive UX when installing high-risk extensions.
- **Documentation & Examples**: Refine and categorize the `docs/` folder.

## What Alpha 2 Should NOT Include
- **Browser Automation**: Too high-risk for early alpha. Deferred.
- **Cloud / Marketplace**: Local-first isolation remains the priority. No remote syncing.
- **Full IDE Sync**: `goat` remains a terminal-first OS layer for Alpha 2. Native IDE overlays (Cursor-style) are deferred.

## Priorities
- **P0**: Core safety and determinism (Rollback/Checkpoint QA, Audit Polish).
- **P1**: Builder Agent UX (Self-Correction stabilization).
- **P2**: TUI/Dashboard read-only surfaces.

## Release & Safety Boundary
- Version Target: `v0.1.0-alpha.2`
- The system must remain physically incapable of bypassing `ApprovalGate` constraints.
- Reverting a patch must accurately restore the previous Git state or manual checkpoint without dangling file handles or partial reverts.

## Known Limitations
- Self-correction cannot currently handle complex structural multi-repo failures.
- TUI integration for patches and `/fix` is limited; users must drop to CLI for some flows.
