import os

cli_tests = """
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_migrate_from_valid() {
        // Just verify it doesn't return an error for supported tools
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
}
"""

cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

if "fn test_handle_migrate_from_valid" not in cli_src:
    with open(cli_file, "a") as f:
        f.write("\n" + cli_tests)

print("CLI tests added.")
