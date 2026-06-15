# GOAT Alpha Blockers Review

This document tracks blocking issues and missing features standing between the current release and a stable Alpha 2 or beyond.

## P0: Must Fix Before Alpha 2 RC
- **Patch Checkpoint Atomicity**: Ensure that if a multi-file patch fails halfway, all touched files revert perfectly using the Git-based safety checkpoints.
- **Extension Safety Audits**: Interactive prompt requires refinement when enabling extensions containing suspicious shell commands.
- **TUI/CLI Routing**: Full loop closure for `goat fix propose` when triggered natively inside the TUI environment.

## P1: Should Fix Before Alpha 2 RC
- **Builder Agent State Resilience**: The `CorrectionContext` parsing logic occasionally drops stdout on poorly structured compiler errors. Need deterministic Rust/Python regex capture.
- **Log Aggregation**: Currently `goat validate` dumps logs asynchronously; we need a cleaner synchronous stream for the user before summarizing.

## P2: Document & Defer
- **Browser Automation Sandbox**: Too dangerous for Alpha 2. Users asking for automated playwright/puppeteer integration will be pointed to Phase 11.
- **Cloud Remote Sync**: Syncing profiles/agents to a remote server is deferred. Local-only remains strictly enforced.

## Later: Post-Alpha Roadmap
- **Marketplace Integration**: Sharing extensions globally.
- **Full IDE Extension Support**: VSCode/IntelliJ visual overlay for the GOAT engine.
- **Multi-Agent Swarm Logic**: Deep concurrent problem solving with 3+ agents.
