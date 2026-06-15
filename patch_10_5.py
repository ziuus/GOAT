import os

# 1. Update src/cli.rs
cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

# Update Quickstart output
quickstart_old = """COMMON JOURNEYS:
• Learn project:         $ goat learn .
• Create mission:        $ goat mission create "<prompt>"
• Inspect tools:         $ goat tools list
• Propose/review patch:  $ goat patch propose
• Run validation:        $ goat validate
• Change approval:       $ goat approval profile set ValidationFast
• Open TUI/Dashboard:    $ goat

Need Migration Help?
Try: $ goat migrate-from claude-code"""

quickstart_new = """COMMON JOURNEYS:
• Learn project:         $ goat learn .
• Create mission:        $ goat mission create "<prompt>"
• Inspect tools:         $ goat tools list
• Propose/review patch:  $ goat patch propose
• Run validation:        $ goat validate
• Use self-correction:   $ goat fix propose --from-validation <id>
• Change approval:       $ goat approval profile set ValidationFast
• Open TUI/Dashboard:    $ goat

Need Migration Help?
Try: $ goat migrate-from <tool>  (e.g. claude-code, aider, cursor, cline)"""

if quickstart_old in cli_src:
    cli_src = cli_src.replace(quickstart_old, quickstart_new)

# Update Commands output
commands_old = """VALIDATION:
  validate       Run workspace verification (tests/build)

SKILLS:"""

commands_new = """VALIDATION:
  validate       Run workspace verification (tests/build)

SELF-CORRECTION:
  fix            Propose a corrective patch from validation failures

SKILLS:"""

if commands_old in cli_src:
    cli_src = cli_src.replace(commands_old, commands_new)

# Update MigrateFrom
migrate_old = """            println!("Ready now: AST context, safe patch workflow, terminal commands.");
            println!("Not ready: Silent file editing without patch review.");"""

migrate_new = """            println!("Ready now: AST context, safe patch workflow, terminal commands.");
            println!("Not ready: Silent file editing without patch review.");
            println!("Blocked for safety: Infinite autonomous retries, non-confirmed command execution.");"""

if migrate_old in cli_src:
    cli_src = cli_src.replace(migrate_old, migrate_new)

migrate_aider_old = """            println!("Ready now: Multi-file intelligence, test-driven validation.");
            println!("Not ready: Direct chat-to-code instant mutation (GOAT is safer by design).");"""

migrate_aider_new = """            println!("Ready now: Multi-file intelligence, test-driven validation.");
            println!("Not ready: Direct chat-to-code instant mutation (GOAT is safer by design).");
            println!("Blocked for safety: File creation/edits bypassing ApprovalGates.");"""

if migrate_aider_old in cli_src:
    cli_src = cli_src.replace(migrate_aider_old, migrate_aider_new)

migrate_gui_old = """            println!("Ready now: Terminal workflows, CLI validation loops.");
            println!("Not ready: Full IDE synchronization (coming in Beta).");"""

migrate_gui_new = """            println!("Ready now: Terminal workflows, CLI validation loops.");
            println!("Not ready: Full IDE synchronization (coming in Beta).");
            println!("Blocked for safety: Unreviewed agent-driven file overwrites.");"""

if migrate_gui_old in cli_src:
    cli_src = cli_src.replace(migrate_gui_old, migrate_gui_new)


with open(cli_file, "w") as f:
    f.write(cli_src)

# 2. Update src/command_registry.rs
reg_file = "src/command_registry.rs"
with open(reg_file, "r") as f:
    reg_src = f.read()

fix_cmd_decl = """        commands.push(CommandDef {
            name: "/fix",
            category: CommandCategory::System,
            status: CommandStatus::Working,
            description: "Propose a patch from a validation failure (Phase 10.4)",
            usage: "/fix propose <validation_id>",
            examples: &["/fix propose val-123"],
            flags: &[],
        });"""

if '"/fix"' not in reg_src:
    # insert before '/quickstart'
    target = 'name: "/quickstart",'
    idx = reg_src.find(target)
    if idx != -1:
        # back up to `commands.push`
        start_idx = reg_src.rfind('commands.push', 0, idx)
        reg_src = reg_src[:start_idx] + fix_cmd_decl + "\n\n        " + reg_src[start_idx:]

with open(reg_file, "w") as f:
    f.write(reg_src)

# 3. Update src/app.rs
app_file = "src/app.rs"
with open(app_file, "r") as f:
    app_src = f.read()

help_old = """                    "   /help           all commands",
                    "   /mission        create/manage missions",
                    "   /status         show system state",
                    "   /doctor         health checks",
                    "   /clear          clear log","""

help_new = """                    "   /help           all commands",
                    "   /quickstart     golden path and common journeys",
                    "   /mission        create/manage missions",
                    "   /status         show system state",
                    "   /doctor         health checks",
                    "   /fix            propose a patch for a failure",
                    "   /clear          clear log","""

if help_old in app_src:
    app_src = app_src.replace(help_old, help_new)

# Also update `/quickstart` and `/fix` matchers in handle_command (app.rs lines ~1300)
# we can just add a matcher for `/quickstart` and `/fix`.

if '"/quickstart" => {' not in app_src:
    q_logic = """            "/quickstart" => {
                let ver = env!("CARGO_PKG_VERSION");
                self.push_log(format!("[HELP] 🐐 GOAT ALPHA QUICKSTART 🐐 v{}", ver));
                self.push_log("[HELP] ─────────────────────────────────────────────────────────");
                self.push_log("[HELP] GOLDEN PATH WORKFLOW:");
                self.push_log("[HELP] 1. /learn .");
                self.push_log("[HELP] 2. /mission create \\\"build feature\\\"");
                self.push_log("[HELP] 3. /patch propose");
                self.push_log("[HELP] 4. /validate");
                self.push_log("[HELP] Try /commands or /doctor to continue exploring.");
                true
            }
            "/fix" => {
                self.push_log("[FIX] 🐐 GOAT SELF-CORRECTION (Phase 10.4)");
                self.push_log("[FIX] To use self-correction, run `goat fix propose --from-validation <id>` from your normal terminal CLI.");
                self.push_log("[FIX] Full TUI integration for /fix is planned for a later phase.");
                true
            }"""
    target2 = '"/commands" | "/cmd" => {'
    app_src = app_src.replace(target2, q_logic + "\n            " + target2)

with open(app_file, "w") as f:
    f.write(app_src)

print("Patch 10.5 logic complete.")
