# GOAT Migration Guide (Alpha)

This guide helps users migrating to GOAT from other AI coding assistants. GOAT is a **local-first, fail-closed Agent OS** designed specifically for safety, deterministic checkpointing, and structural reasoning.

---

## 1. Migrating from CLI-First Tools (Claude Code, OpenCode, OpenClaw)
These tools typically provide a CLI loop that edits files silently and autonomously commits changes.

- **What you expect:** `claude` drops you into a loop. You ask for a feature, and it edits your files, runs commands, and commits without your explicit intervention.
- **GOAT Equivalent:** `goat mission create "build feature"`, followed by `goat patch propose` and `goat validate`.
- **Ready now:** AST context mapping (`goat learn`), safe patch workflow, terminal commands.
- **Partial features:** TUI chat is functional but patch integration within the TUI requires explicit commands.
- **Blocked for safety:** Silent file editing and autonomous non-confirmed command execution. GOAT always goes through `ApprovalGate` and generates explicit Checkpoints instead of silent auto-commits.

## 2. Migrating from Editor-Centric Tools (Aider)
Aider focuses on instant file editing and chat in the terminal, often modifying files on disk directly as the LLM streams.

- **What you expect:** You run `aider`, use `/add <file>`, and chat to instantly mutate code.
- **GOAT Equivalent:** `goat learn .` (automatically builds a repo map) + `goat patch propose`.
- **Ready now:** Multi-file intelligence (via Brain Index and AST mapping), test-driven validation workflows (`goat validate`).
- **Partial features:** In-terminal chat is available via `goat`, but instant streaming edits are fundamentally against GOAT's architecture.
- **Blocked for safety:** Direct chat-to-code instant mutation without an explicit review phase. GOAT requires patch review.

## 3. Migrating from GUI/IDE Assistants (Cline, Continue, Cursor, Windsurf)
These IDE integrations often feature sidebars, inline diffs, tab context, and "apply to editor" buttons.

- **What you expect:** IDE sidebars, highlight-to-edit, direct editor tab context.
- **GOAT Equivalent:** GOAT is inherently terminal-native, but it builds structural context without needing IDE tabs. You view diffs via `goat patch list`.
- **Ready now:** Terminal workflows, rigorous CLI validation loops, and safe deterministic rollbacks.
- **Partial features:** MCP extensions allow GOAT to connect with some external tooling.
- **Blocked for safety:** Unreviewed agent-driven file overwrites.

## 4. Migrating from Generic AI Tools (Codex CLI, Gemini CLI, Hermes, Little Bird)
These tools focus on executing one-off instructions or scripts.

- **What you expect:** Running `hermes "do X"` and letting it run an invisible background loop.
- **GOAT Equivalent:** `goat tools list` to view capabilities. Missions handle complex multi-step instructions (`goat mission create`).
- **Ready now:** Explicit tool permissions (`ApprovalProfile`), subagent delegation.
- **Blocked for safety:** Open-ended infinite agent loops. GOAT has strict iteration limits and self-correction guardrails (e.g. max 3 retries in `goat fix propose`).

---

## Quickstart for Migrators
1. Run `goat doctor alpha` to check your configuration.
2. Run `goat learn .` in your workspace.
3. Review available tools: `goat tools list`.
4. Create a mission and review the patch safely.
