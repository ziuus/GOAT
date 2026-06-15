# GOAT Extension Audit System

The GOAT Extension Audit System (Phase 10.3) provides deep, deterministic risk scoring and validation for installed extensions.

## Goal
Harden the extension system by ensuring no unsafe extension can be enabled silently. All extensions are subjected to a multi-point inspection before they are marked active.

## Audit Checks
- **Path Traversal & Absolute Paths**: Blocks `../` or `/` in any skill, validation recipe, or agent path.
- **Missing Files**: Warns or blocks if an installed extension is missing files declared in its entrypoints.
- **Suspicious Commands**: Scans tool commands for dangerous shell metacharacters (`|`, `;`, `&`) or risky executables (`rm`, `sudo`, `curl`, `wget`, `npm`, `cargo`, `apt`, `brew`).
- **Secret Metadata**: Warns if MCP server arguments contain secret-like keywords (`.env`, `key`, `token`, `password`, `credential`).

## Commands
- `goat extension audit <id>`: Run the full audit on a specific installed extension.
- `goat extension audit-all`: Summarize the audit status of all installed extensions.

## Enable Flow
1. `goat extension enable <id>` is executed.
2. The system runs `manager.audit(id)`.
3. If `final_status` is `invalid`, the command is aborted immediately.
4. If `final_status` is `warning` or `risk_level` is High/Critical, an interactive prompt requires user confirmation.
5. Extensions are NEVER silently enabled.

## Security Constraints
- MCP servers are NEVER auto-started.
- Validation recipes are NEVER auto-run.
- Skills are NEVER globally installed without explicit namespace prefixing.
## Phase 10.7 Updates\n- `goat extension enable` clearly lists blocked permissions and required user confirmations to maintain safety bounds.
