# GOAT Alpha 1 Quickstart

Welcome to GOAT (General Objective Agentic Task-engine). This guide is tailored for users participating in the Alpha 1 phase who may be migrating from other AI coding assistants (like Claude Code, Aider, or Cline).

GOAT emphasizes **safety, transparency, and explicit permission** over autonomous guesswork. Every action is audited and, by default, verified via the `ApprovalGate`.

## 1. Install & Verify

If you are building from source:
```bash
cargo build --release --bin goat
# Or place it in your path:
cargo install --path .
```

Verify your installation:
```bash
goat --version
goat doctor alpha
```

### Separate local profile (Linux)

To keep GOAT's local configuration and data apart from your normal profile, set **both** XDG paths for each invocation. From a shell in the source checkout after building:

```bash
profile="$HOME/goat-portable"
goat_portable() {
    XDG_CONFIG_HOME="$profile/config" XDG_DATA_HOME="$profile/data" ./target/release/goat "$@"
}

goat_portable config-path
goat_portable data-path
goat_portable memory add --scope system --text "Example local memory"
goat_portable memory search "Example local memory"
```

These inspection and manual memory commands run locally without an LLM request. Use the same XDG paths when reopening the profile. This is a separate storage location, not a security sandbox: provider environment variables and any configuration in the selected profile still apply. A standalone `--config` override does not isolate the data directory. Stop GOAT before making a backup, and keep backed-up configuration and memory private.

### Export or restore selected local state (Linux)

Stop GOAT and any daemon using the selected profile before taking a snapshot. From the same source checkout and with the `goat_portable` function above:

```bash
goat_portable snapshot export "$HOME/goat-state.json"
mkdir -p "$HOME/goat-restores"
goat_portable snapshot restore "$HOME/goat-state.json" "$HOME/goat-restores"
```

The export refuses an existing output path. Restore prints the path of a **new** portable profile, never overwriting an existing one. Set `profile` to the printed path before reopening it with `goat_portable`.

The versioned snapshot includes only structured memories and JSON mission records, up to 16 MiB and 10,000 records. It excludes configuration and credentials files, databases, raw chat and narrative memory files, logs, scheduled jobs, and tools. Running missions and unrecognized or corrupt records are refused. It checks for recognizable credentials, but is not a general secret scrubber: the contents remain private. This is a selective transfer, not a full backup or migration of GOAT or Dot.

## 2. Learn a Project

GOAT relies on an intelligent repository map instead of just sending all files to an LLM. When entering a new workspace:
```bash
cd /your/project
goat learn
```
This parses the AST and builds a local-first graph of your code structure.

## 3. Create a Mission

Missions track ongoing objectives and help subagents stay focused.
```bash
goat mission plan "Refactor the database adapter to use connection pooling"
goat mission status
```

Planning is deterministic and local; it saves a plan with pending steps, rather than starting agents. On Linux, mission plans use the same XDG data directory as the portable profile.

## 4. Launching the TUI (Optional but Recommended)

You can use GOAT entirely via single CLI commands, or drop into the interactive Terminal User Interface:
```bash
goat
```
Inside the TUI, type `/tools` to see the dashboard, or `/help` to see available slash commands.

## 5. Propose and Apply Edits

GOAT does not write to your files autonomously behind your back.
```bash
# Propose a change
goat patch propose --mission <mission-id>

# Review patches
goat patch list
goat diff analyze patch-<id>

# Apply the patch if safe
goat patch apply patch-<id>
```

## 6. Run Validations and Skills

You can safely run recipes configured for your environment:
```bash
goat validate --recipe cargo-test
```
For full reusable skill workflows from extensions:
```bash
goat tools prepare ext-skill-format
goat tools invoke ext-skill-format
```

## Migration Notes

* **No direct shell execution:** If you type `npm install` in the chat, GOAT won't blindly run it unless it passes `ApprovalGate` or is triggered through a validated Capability.
* **Fail-Closed:** When in doubt, GOAT halts and asks for approval.
* **Persistent Memory:** GOAT remembers project architecture decisions across sessions. You can query it via `goat memory search "how does auth work"`.

Enjoy building with GOAT!

## Migrating from other tools?
Check out the [Migration Guide](GOAT_MIGRATION_GUIDE.md).
