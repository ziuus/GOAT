import os

cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

# Refactor quickstart
quickstart_old = """        Command::Quickstart => {
            let version = env!("CARGO_PKG_VERSION");
            let quickstart_text = format!("""

quickstart_new = """        Command::Quickstart => {
            let quickstart_text = generate_quickstart_text();
            println!("{}", quickstart_text);
            Ok(true)
        }"""

quickstart_fn = """
pub(crate) fn generate_quickstart_text() -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!("""

if quickstart_old in cli_src:
    cli_src = cli_src.replace(quickstart_old, quickstart_fn)
    target = """,
                version
            );
            println!("{}", quickstart_text);
            Ok(true)
        }"""
    target_new = """,
        version
    )
}
        Command::Quickstart => {
            println!("{}", generate_quickstart_text());
            Ok(true)
        }"""
    cli_src = cli_src.replace(target, target_new)


# Refactor commands
commands_old = """        Command::Commands => {
            println!(
                r#"
🐐 GOAT Commands by Workflow"""

commands_fn = """
pub(crate) fn generate_commands_text() -> &'static str {
                r#"
🐐 GOAT Commands by Workflow"""

if commands_old in cli_src:
    cli_src = cli_src.replace(commands_old, commands_fn)
    
    target_cmd_end = """Run `goat <command> --help` for details on any command.
#"
            );
            Ok(true)
        }"""
    target_cmd_end_new = """Run `goat <command> --help` for details on any command.
#"
}
        Command::Commands => {
            println!("{}", generate_commands_text());
            Ok(true)
        }"""
    cli_src = cli_src.replace(target_cmd_end, target_cmd_end_new)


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
print("CLI refactor and tests completed.")
