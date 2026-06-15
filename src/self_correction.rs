use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionContext {
    pub mission_id: Option<String>,
    pub patch_id: Option<String>,
    pub validation_id: Option<String>,
    pub project_path: PathBuf,
    pub failed_command: String,
    pub failure_summary: String,
    pub suspected_files: Vec<String>,
    pub previous_risk_level: Option<crate::approval::RiskLevel>,
    pub retry_attempt: u32,
    pub max_retries: u32,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub struct FailureSummary {
    pub command_run: String,
    pub exit_code: Option<i32>,
    pub failed_phase: String, // "build", "test", "lint", "typecheck", "unknown"
    pub top_error_lines: String,
    pub suspected_files: Vec<String>,
    pub likely_language: String,
    pub short_summary: String,
    pub appears_patch_related: bool,
    pub suggested_next_action: String,
}

pub struct SelfCorrectionManager;

impl Default for SelfCorrectionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SelfCorrectionManager {
    pub fn new() -> Self {
        Self
    }

    pub fn summarize_failure(
        command: &str,
        exit_code: Option<i32>,
        log_content: &str,
    ) -> FailureSummary {
        let (failed_phase, likely_language) = Self::detect_phase_and_language(command);

        // Truncate if log is too large to process completely, though basic string matching is fast.
        let safe_log = if log_content.len() > 500_000 {
            &log_content[..500_000]
        } else {
            log_content
        };

        let suspected_files = Self::extract_suspected_files(safe_log, &likely_language);
        let top_error_lines = Self::extract_top_error_lines(safe_log, &likely_language);

        let appears_patch_related = !suspected_files.is_empty() || safe_log.contains("error[E");

        FailureSummary {
            command_run: command.to_string(),
            exit_code,
            failed_phase,
            top_error_lines,
            suspected_files,
            likely_language,
            short_summary: "Validation step failed due to errors in output log.".to_string(),
            appears_patch_related,
            suggested_next_action: "Review suspected files and propose a corrective patch."
                .to_string(),
        }
    }

    fn detect_phase_and_language(command: &str) -> (String, String) {
        if command.contains("cargo test") || command.contains("pytest") {
            (
                "test".to_string(),
                if command.contains("cargo") {
                    "Rust"
                } else {
                    "Python"
                }
                .to_string(),
            )
        } else if command.contains("cargo check") || command.contains("cargo build") {
            ("build".to_string(), "Rust".to_string())
        } else if command.contains("npm run build") || command.contains("pnpm build") {
            ("build".to_string(), "Node".to_string())
        } else if command.contains("npm run lint") || command.contains("pnpm lint") {
            ("lint".to_string(), "Node".to_string())
        } else {
            ("unknown".to_string(), "unknown".to_string())
        }
    }

    fn extract_suspected_files(log_content: &str, language: &str) -> Vec<String> {
        let mut files = Vec::new();
        for line in log_content.lines() {
            let line = line.trim();
            if language == "Rust" {
                if let Some(path) = line.strip_prefix("--> ") {
                    let path_only = path.split(':').next().unwrap_or(path);
                    if !files.contains(&path_only.to_string()) {
                        files.push(path_only.to_string());
                    }
                }
            } else if language == "Python" {
                if line.starts_with("File \"")
                    && line.contains(".py\"")
                    && let Some(start) = line.find('"')
                    && let Some(end) = line[start + 1..].find('"')
                {
                    let f = &line[start + 1..start + 1 + end];
                    if !files.contains(&f.to_string()) {
                        files.push(f.to_string());
                    }
                }
            } else if language == "Node"
                && (line.contains("src/") || line.contains(".ts") || line.contains(".js"))
            {
                // Simple heuristic
                for word in line.split_whitespace() {
                    if word.contains("src/") || word.contains(".ts") || word.contains(".js") {
                        let clean = word.replace(['(', ')'], "");
                        let clean = clean.split(':').next().unwrap_or(&clean).to_string();
                        if !files.contains(&clean) {
                            files.push(clean);
                        }
                    }
                }
            }
        }
        files
    }

    fn extract_top_error_lines(log_content: &str, language: &str) -> String {
        let mut error_lines = Vec::new();
        let mut capture_next = 0;

        for line in log_content.lines() {
            if error_lines.len() > 50 {
                break; // Prevent unbounded capture on spammy logs
            }

            let lower = line.to_lowercase();
            if capture_next > 0 {
                error_lines.push(line.to_string());
                capture_next -= 1;
                continue;
            }

            if language == "Rust" && (lower.contains("error[") || lower.contains("panicked at")) {
                error_lines.push(line.to_string());
                capture_next = 5;
            } else if language == "Python" && lower.contains("traceback (most recent call last):") {
                error_lines.push(line.to_string());
                capture_next = 8;
            } else if lower.contains("error:")
                || lower.contains("fail")
                || lower.contains("exception")
            {
                if !error_lines.contains(&line.to_string()) {
                    error_lines.push(line.to_string());
                    capture_next = 3;
                }
            }
        }

        if error_lines.is_empty() {
            // Default: just take last 15 lines if no specific pattern found
            let lines: Vec<&str> = log_content.lines().collect();
            let start = if lines.len() > 15 {
                lines.len() - 15
            } else {
                0
            };
            lines[start..].join("\n")
        } else {
            error_lines.join("\n")
        }
    }

    pub fn generate_correction_context(
        &self,
        val_id: Option<String>,
        command: &str,
        log_content: &str,
        project_path: PathBuf,
    ) -> Result<CorrectionContext, String> {
        let summary = Self::summarize_failure(command, Some(1), log_content);

        if log_content.len() > 5_000_000 {
            return Err("Correction blocked: validation log is too large".to_string());
        }

        // We check if protected files would be required implicitly if it touched risky paths.
        for f in &summary.suspected_files {
            if f.contains("Cargo.lock")
                || f.contains("package-lock.json")
                || f.contains("yarn.lock")
            {
                return Err("Correction blocked: failure involves protected lockfiles. Manual review required.".to_string());
            }
        }

        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Ok(CorrectionContext {
            mission_id: None,
            patch_id: None,
            validation_id: val_id,
            project_path,
            failed_command: command.to_string(),
            failure_summary: format!(
                "Phase: {}\nTop errors:\n{}\n",
                summary.failed_phase, summary.top_error_lines
            ),
            suspected_files: summary.suspected_files,
            previous_risk_level: None,
            retry_attempt: 1, // Default to first attempt
            max_retries: 3,
            timestamp: now,
        })
    }
}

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
        assert!(
            summary
                .suspected_files
                .contains(&"/app/src/main.py".to_string())
        );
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
