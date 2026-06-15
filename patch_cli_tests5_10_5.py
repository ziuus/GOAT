import os

# Fix 1: app.rs unreachable pattern
app_file = "src/app.rs"
with open(app_file, "r") as f:
    app_src = f.read()

target_remove = """            "/quickstart" => {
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
"""

if target_remove in app_src:
    app_src = app_src.replace(target_remove, "")
with open(app_file, "w") as f:
    f.write(app_src)

# Fix 2: command_registry.rs CommandSurface::cli_only() -> CommandSurface::both()
cmd_file = "src/command_registry.rs"
with open(cmd_file, "r") as f:
    cmd_src = f.read()

if "CommandSurface::cli_only()" in cmd_src:
    cmd_src = cmd_src.replace("CommandSurface::cli_only()", "CommandSurface::both()")
with open(cmd_file, "w") as f:
    f.write(cmd_src)

print("Errors fixed.")
