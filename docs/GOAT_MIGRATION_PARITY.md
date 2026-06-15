# GOAT Migration Parity

This document outlines feature parity and workflow alignment when migrating to GOAT from other leading AI agent tools.

## Alpha 2 Migration Readiness

### Users from Claude Code
- **Readiness**: Ready enough for Alpha 2.
- **Status**: The command mappings (`goat learn .` vs `claude -c`, etc.) are strong. However, GOAT explicitly forces manual `ApprovalGate` consent rather than auto-applying patches silently like Claude Code often does.

### Users from OpenCode / OpenClaw
- **Readiness**: Ready enough for Alpha 2.
- **Status**: Terminal-native developers will feel at home. GOAT’s checkpoint safety vastly outpaces OpenCode’s manual rollback requirements.

### Users from Aider
- **Readiness**: Partial.
- **Status**: Aider excels at rapid, raw file editing within a single chat session. GOAT’s `goat patch propose` mechanism introduces friction intentionally for safety. Power users of Aider may find GOAT slower initially, though safer for large architectural changes.

### Users from Cline
- **Readiness**: Partial.
- **Status**: Cline provides an IDE-integrated task loop. GOAT operates entirely in the terminal (`goat`). The context awareness is comparable, but IDE UI integration is deferred.

### Users from Continue
- **Readiness**: Deferred.
- **Status**: Continue is an IDE plugin. GOAT provides no IDE plugin equivalent yet. Workflow translations are conceptual rather than 1:1.

### Users from Cursor / Windsurf
- **Readiness**: Deferred.
- **Status**: These are full IDE environments. GOAT serves as an independent terminal OS. Migration implies splitting workflow (Cursor for manual edits, GOAT for agentic automation).

### Users from Codex / Gemini CLI
- **Readiness**: Ready enough for Alpha 2.
- **Status**: Users used to simple CLI wrappers will immediately benefit from GOAT’s `ExtensionRegistry` and structured memory without sacrificing CLI speed.

### Users from Hermes / Little Bird-style agents
- **Readiness**: Intentionally Blocked for Safety.
- **Status**: Unsupervised, infinite-retry agents are structurally blocked by GOAT. The max retry loop on self-correction is capped at 3, and autonomous silent mutations are rejected at the `ApprovalGate`.

### Users from Browser-Automating Agents (e.g. Browser-Use, Agent-Browser)
- **Readiness**: Planned (Phase 11).
- **Status**: GOAT does not currently automate browsers. Users migrating from web-scraping or browser-testing AI agents will not find full functionality in Alpha 2. Phase 11 will introduce these capabilities safely, guarded by `ApprovalGate`, heavily restricting automated logins, destructive clicks, and credentials.
