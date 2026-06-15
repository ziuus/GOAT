import os

cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

funcs = """
pub(crate) fn generate_quickstart_text() -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!(
        r#"
============================================================
              🐐 GOAT ALPHA QUICKSTART 🐐                 
============================================================

Version: {}
GOAT Identity: A local-first, agentic OS focusing on safety and deterministic checkpoints.

⚠️ SAFETY REMINDER ⚠️
GOAT requires explicit approvals for high-risk actions. No commands or file changes happen silently.

✨ GOLDEN PATH WORKFLOW ✨
1. goat learn .
2. goat mission create "build my feature"
3. goat patch propose
4. goat validate

🚀 NEXT RECOMMENDED COMMAND:
$ goat doctor alpha

COMMON JOURNEYS:
• Learn project:         $ goat learn .
• Create mission:        $ goat mission create "<prompt>"
• Inspect tools:         $ goat tools list
• Propose/review patch:  $ goat patch propose
• Run validation:        $ goat validate
• Use self-correction:   $ goat fix propose --from-validation <id>
• Change approval:       $ goat approval profile set ValidationFast
• Open TUI/Dashboard:    $ goat

Need Migration Help?
Try: $ goat migrate-from <tool>  (e.g. claude-code, aider, cursor, cline)
============================================================
"#,
        version
    )
}

pub(crate) fn generate_commands_text() -> &'static str {
    r#"
🐐 GOAT Commands by Workflow

START HERE:
  quickstart     Show the interactive quickstart guide
  commands       Show this grouped command list
  migrate-from   Help for migrating from other tools

PROJECTS:
  learn          Analyze repository and build context map
  project        Manage project settings and structure

MISSIONS:
  mission        Create, list, and resume missions

PATCHES/CHECKPOINTS:
  patch          Generate, review, and apply code changes
  checkpoint     Manage Git-based safety checkpoints

VALIDATION:
  validate       Run workspace verification (tests/build)

SELF-CORRECTION:
  fix            Propose a corrective patch from validation failures

SKILLS:
  skills         Manage reusable workflow skills

MEMORY:
  sessions       List session history
  memory         Curate specific memories for the brain

AGENTS:
  agents         Manage AI agents (Builder, Designer, etc.)

EXTENSIONS/TOOLS:
  tools          Execute specific tools or recipes
  extension      Manage MCP extensions

APPROVAL/SAFETY:
  approval       Manage safety profiles (e.g., ValidationFast)
  capability     List available capabilities and permissions

DIAGNOSTICS:
  doctor         Check system health and readiness

Run `goat <command> --help` for details on any command.
"#
}
"""

if "pub(crate) fn generate_quickstart_text" not in cli_src:
    # insert before fn handle_migrate_from
    target = "fn handle_migrate_from"
    cli_src = cli_src.replace(target, funcs + "\n" + target)

# Replace usage in match
quickstart_match_old = """        Command::Quickstart => {
            let version = env!("CARGO_PKG_VERSION");
            let quickstart_text = format!(
                r#"
============================================================
              🐐 GOAT ALPHA QUICKSTART 🐐                 
============================================================

Version: {}
GOAT Identity: A local-first, agentic OS focusing on safety and deterministic checkpoints.

⚠️ SAFETY REMINDER ⚠️
GOAT requires explicit approvals for high-risk actions. No commands or file changes happen silently.

✨ GOLDEN PATH WORKFLOW ✨
1. goat learn .
2. goat mission create "build my feature"
3. goat patch propose
4. goat validate

🚀 NEXT RECOMMENDED COMMAND:
$ goat doctor alpha

COMMON JOURNEYS:
• Learn project:         $ goat learn .
• Create mission:        $ goat mission create "<prompt>"
• Inspect tools:         $ goat tools list
• Propose/review patch:  $ goat patch propose
• Run validation:        $ goat validate
• Use self-correction:   $ goat fix propose --from-validation <id>
• Change approval:       $ goat approval profile set ValidationFast
• Open TUI/Dashboard:    $ goat

Need Migration Help?
Try: $ goat migrate-from <tool>  (e.g. claude-code, aider, cursor, cline)
============================================================
"#,
                version
            );
            println!("{}", quickstart_text);
            Ok(true)
        }"""

quickstart_match_new = """        Command::Quickstart => {
            println!("{}", generate_quickstart_text());
            Ok(true)
        }"""

if quickstart_match_old in cli_src:
    cli_src = cli_src.replace(quickstart_match_old, quickstart_match_new)

commands_match_old = """        Command::Commands => {
            println!(
                r#"
🐐 GOAT Commands by Workflow

START HERE:
  quickstart     Show the interactive quickstart guide
  commands       Show this grouped command list
  migrate-from   Help for migrating from other tools

PROJECTS:
  learn          Analyze repository and build context map
  project        Manage project settings and structure

MISSIONS:
  mission        Create, list, and resume missions

PATCHES/CHECKPOINTS:
  patch          Generate, review, and apply code changes
  checkpoint     Manage Git-based safety checkpoints

VALIDATION:
  validate       Run workspace verification (tests/build)

SELF-CORRECTION:
  fix            Propose a corrective patch from validation failures

SKILLS:
  skills         Manage reusable workflow skills

MEMORY:
  sessions       List session history
  memory         Curate specific memories for the brain

AGENTS:
  agents         Manage AI agents (Builder, Designer, etc.)

EXTENSIONS/TOOLS:
  tools          Execute specific tools or recipes
  extension      Manage MCP extensions

APPROVAL/SAFETY:
  approval       Manage safety profiles (e.g., ValidationFast)
  capability     List available capabilities and permissions

DIAGNOSTICS:
  doctor         Check system health and readiness

Run `goat <command> --help` for details on any command.
"#
            );
            Ok(true)
        }"""

commands_match_new = """        Command::Commands => {
            println!("{}", generate_commands_text());
            Ok(true)
        }"""

if commands_match_old in cli_src:
    cli_src = cli_src.replace(commands_match_old, commands_match_new)

test_additions = """
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_migrate_from_valid() {
        let tools = vec!["claude-code", "opencode", "openclaw", "aider", "cline", "continue", "cursor", "windsurf", "codex", "gemini", "hermes", "little-bird"];
        for tool in tools {
            let res = handle_migrate_from(tool);
            assert!(res.is_ok(), "Failed for valid tool {}", tool);
        }
    }

    #[test]
    fn test_handle_migrate_from_invalid() {
        let res = handle_migrate_from("chatgpt");
        assert!(res.is_err());
        assert!(res.unwrap_err().to_string().contains("Unknown tool"));
    }

    #[test]
    fn test_quickstart_output() {
        let text = generate_quickstart_text();
        assert!(text.contains("GOLDEN PATH WORKFLOW"));
        assert!(text.contains("Use self-correction"));
        assert!(text.contains("goat fix propose --from-validation <id>"));
    }

    #[test]
    fn test_commands_output() {
        let text = generate_commands_text();
        assert!(text.contains("START HERE:"));
        assert!(text.contains("SELF-CORRECTION:"));
        assert!(text.contains("fix            Propose a corrective patch"));
    }
}
"""

if "mod tests" not in cli_src:
    cli_src += "\n" + test_additions

with open(cli_file, "w") as f:
    f.write(cli_src)
print("CLI safely refactored and tests added.")
