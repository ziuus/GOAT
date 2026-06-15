# GOAT Self-Correction Alpha Base (Phase 10.4)

## Goal
Turn validation failures into actionable correction context WITHOUT creating an unsafe, autonomous retry loop.

## Overview
When `goat validate` fails (e.g. tests fail, build errors out), GOAT captures the output log and extracts:
- Top error lines
- Phase of failure (build, test, lint)
- Suspected files (e.g. `src/main.rs`, `src/App.tsx`)

It does **not** silently rewrite files or silently retry the command.

## `goat fix propose`
If a validation fails, GOAT suggests running:
`goat fix propose --from-validation <id>`

You can also run it against any arbitrary log:
`goat fix propose --log <path/to/log.txt>`

**What this command does:**
1. Loads the specified validation log.
2. Extracts suspected files and creates a `CorrectionContext`.
3. Verifies guardrails (see below).
4. Summarizes the failure and outputs it.
5. In a future phase, it will pass this context to the Builder Agent to generate a standard patch proposal.

**What it does NOT do:**
- It does NOT auto-apply patches.
- It does NOT auto-rerun the validation.
- It does NOT hide failures.

## Guardrails
To prevent infinite, destructive, or costly LLM loops:
1. **Max Retries:** Limited to 3 corrections per patch.
2. **Huge Logs Blocked:** Logs over 5MB are rejected to prevent context-window overflow.
3. **Protected Files Blocked:** If the error suggests modifying `Cargo.lock`, `package-lock.json`, etc., GOAT will abort and require manual intervention.
4. **Validation Required:** Every attempt strictly goes back through the standard `ApprovalGate` validation workflow.
## Phase 10.7 Updates\n- Improved TUI guidance for routing failed validations out to the CLI natively.\n- More resilient Python/Rust compiler log truncation and stdout/stderr capture handling up to 50 bounding lines.
