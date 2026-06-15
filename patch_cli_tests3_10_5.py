import os

cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

# Append more tests
test_additions = """
    #[test]
    fn test_quickstart_output() {
        let text = generate_quickstart_text();
        assert!(text.contains("GOLDEN PATH WORKFLOW"));
        assert!(text.contains("Use self-correction"));
        assert!(text.contains("goat fix propose --from-validation"));
    }

    #[test]
    fn test_commands_output() {
        let text = generate_commands_text();
        assert!(text.contains("START HERE:"));
        assert!(text.contains("SELF-CORRECTION:"));
        assert!(text.contains("fix            Propose a corrective patch"));
    }
"""

if "test_quickstart_output" not in cli_src:
    cli_src = cli_src.replace("    #[test]\n    fn test_handle_migrate_from_valid() {", test_additions + "\n    #[test]\n    fn test_handle_migrate_from_valid() {")

with open(cli_file, "w") as f:
    f.write(cli_src)
print("CLI tests completed.")
