import os

# 1. Update src/cli.rs Fix struct
cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

fix_struct_old = """    Fix {
        /// Action to perform: propose
        #[arg(default_value = "propose")]
        action: String,
        /// From validation ID
        #[arg(long = "from-validation")]
        from_validation: Option<String>,
    },"""

fix_struct_new = """    Fix {
        /// Action to perform: propose
        #[arg(default_value = "propose")]
        action: String,
        /// From validation ID
        #[arg(long = "from-validation")]
        from_validation: Option<String>,
        /// From raw log file
        #[arg(long)]
        log: Option<String>,
    },"""

if fix_struct_old in cli_src:
    cli_src = cli_src.replace(fix_struct_old, fix_struct_new)

# 2. Add handle_fix_command logic in cli.rs
handle_fix_old = """        Command::Fix {
            action,
            from_validation,
        } => {
            println!(
                "Fix command not yet implemented. Action: {}, Validation: {:?}",
                action, from_validation
            );
            Ok(true)
        }"""

handle_fix_new = """        Command::Fix {
            action,
            from_validation,
            log,
        } => {
            handle_fix_command(paths, action, from_validation, log)?;
            Ok(true)
        }"""

if handle_fix_old in cli_src:
    cli_src = cli_src.replace(handle_fix_old, handle_fix_new)

handle_fix_impl = """
fn handle_fix_command(
    paths: &crate::paths::GoatPaths,
    action: &str,
    from_validation: &Option<String>,
    log: &Option<String>,
) -> anyhow::Result<()> {
    use crate::self_correction::SelfCorrectionManager;
    use std::fs;

    if action != "propose" && action != "analyze" {
        println!("Unknown action: {}", action);
        return Ok(());
    }

    let manager = SelfCorrectionManager::new();

    let (log_content, command, project_path, val_id) = if let Some(id) = from_validation {
        let val_mgr = crate::validation::ValidationManager::new();
        let results = val_mgr.list_validations()?;
        if let Some(val) = results.iter().find(|v| v.validation_id == *id) {
            let log_path = val.full_log_path.clone().unwrap_or_else(|| {
                paths.data_dir.join("validation-logs").join(format!("{}.log", id))
            });
            if !log_path.exists() {
                anyhow::bail!("Log file not found: {}", log_path.display());
            }
            let content = fs::read_to_string(&log_path)?;
            (content, val.command.clone(), val.working_directory.clone(), Some(id.clone()))
        } else {
            anyhow::bail!("Validation ID not found: {}", id);
        }
    } else if let Some(log_path) = log {
        let p = std::path::PathBuf::from(log_path);
        if !p.exists() {
            anyhow::bail!("Log file not found: {}", p.display());
        }
        let content = fs::read_to_string(&p)?;
        (content, "unknown command".to_string(), std::env::current_dir()?, None)
    } else {
        anyhow::bail!("Must provide either --from-validation <id> or --log <path>");
    };

    println!("Analyzing failure for command: {}", command);
    
    match manager.generate_correction_context(val_id, &command, &log_content, project_path) {
        Ok(ctx) => {
            println!("--- Correction Context ---");
            println!("Failed Phase: {:?}", ctx.failure_summary.lines().next().unwrap_or(""));
            println!("Suspected Files: {:?}", ctx.suspected_files);
            
            if action == "analyze" {
                println!("\\nAnalysis complete. No patch proposal generated.");
                return Ok(());
            }
            
            println!("\\nAction: To propose a patch, GOAT would normally hand this context to the Builder Agent.");
            println!("(Auto-apply is DISABLED by Phase 10.4 constraints).");
            println!("Manual review required.");
        }
        Err(e) => {
            println!("\\n[BLOCKED] {}", e);
        }
    }

    Ok(())
}
"""

if "fn handle_fix_command(" not in cli_src:
    cli_src = cli_src.replace("fn handle_sessions_command(", handle_fix_impl + "\n// ── sessions command ──────────────────────────────────────────────────────────\nfn handle_sessions_command(")


with open(cli_file, "w") as f:
    f.write(cli_src)

# 3. Add tests to self_correction.rs
sc_file = "src/self_correction.rs"
with open(sc_file, "r") as f:
    sc_src = f.read()

sc_tests = """
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_summarize_rust_compile_error() {
        let log = r#"
   Compiling goat v0.1.0 (/path)
error[E0425]: cannot find value `foo` in this scope
  --> src/main.rs:10:5
   |
10 |     foo();
   |     ^^^ not found in this scope
"#;
        let summary = SelfCorrectionManager::summarize_failure("cargo build", Some(101), log);
        assert_eq!(summary.failed_phase, "build");
        assert_eq!(summary.likely_language, "Rust");
        assert!(summary.suspected_files.contains(&"src/main.rs".to_string()));
        assert!(summary.top_error_lines.contains("error[E0425]"));
        assert!(summary.appears_patch_related);
    }

    #[test]
    fn test_summarize_python_traceback() {
        let log = r#"
Traceback (most recent call last):
  File "/app/src/main.py", line 42, in <module>
    main()
  File "/app/src/main.py", line 10, in main
    1 / 0
ZeroDivisionError: division by zero
"#;
        let summary = SelfCorrectionManager::summarize_failure("pytest", Some(1), log);
        assert_eq!(summary.failed_phase, "test");
        assert_eq!(summary.likely_language, "Python");
        assert!(summary.suspected_files.contains(&"/app/src/main.py".to_string()));
        assert!(summary.top_error_lines.contains("ZeroDivisionError"));
    }

    #[test]
    fn test_summarize_node_error() {
        let log = r#"
Failed to compile.

src/App.tsx:10:5 - error TS2304: Cannot find name 'foo'.
"#;
        let summary = SelfCorrectionManager::summarize_failure("npm run build", Some(1), log);
        assert_eq!(summary.failed_phase, "build");
        assert_eq!(summary.likely_language, "Node");
        assert!(summary.suspected_files.contains(&"src/App.tsx".to_string()));
    }

    #[test]
    fn test_large_log_truncation() {
        let mut log = String::new();
        for _ in 0..600_000 {
            log.push_str("a");
        }
        let summary = SelfCorrectionManager::summarize_failure("cargo test", Some(1), &log);
        // It should successfully process without panicking
        assert_eq!(summary.failed_phase, "test");
    }

    #[test]
    fn test_protected_file_blocked() {
        let log = r#"
error: failed to select a version for the requirement
  --> Cargo.lock:10
"#;
        let mgr = SelfCorrectionManager::new();
        let res = mgr.generate_correction_context(None, "cargo build", log, PathBuf::from("."));
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("blocked"));
    }

    #[test]
    fn test_huge_log_blocked() {
        let mut log = String::new();
        for _ in 0..5_000_001 {
            log.push_str("a");
        }
        let mgr = SelfCorrectionManager::new();
        let res = mgr.generate_correction_context(None, "cargo test", &log, PathBuf::from("."));
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("too large"));
    }
}
"""

if "mod tests" not in sc_src:
    with open(sc_file, "a") as f:
        f.write("\n" + sc_tests)

print("Patching complete.")
