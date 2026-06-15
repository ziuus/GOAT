use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchEdit {
    pub path: String,
    pub original_content: String,
    pub new_content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchProposal {
    pub patch_id: String,
    pub mission_id: String,
    pub project_id: String,
    pub title: String,
    pub summary: String,
    pub edits: Vec<PatchEdit>,
    pub diff_preview: String,
    pub risk_level: String,
    pub estimated_impact: String,
    pub checkpoint_required: bool,
    pub suggested_validation: Option<String>,
    pub status: String,
    pub created_at: u64,
    pub applied_at: Option<u64>,
    pub checkpoint_id: Option<String>,
}

pub struct PatchManager {
    storage_dir: PathBuf,
}

impl Default for PatchManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PatchManager {
    pub fn new() -> Self {
        let storage_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("goat")
            .join("patches");
        let _ = fs::create_dir_all(&storage_dir);
        Self { storage_dir }
    }

    pub fn get_patches(&self) -> Vec<PatchProposal> {
        let mut patches = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.storage_dir) {
            for entry in entries.flatten() {
                if entry.path().extension().is_some_and(|ext| ext == "json")
                    && let Ok(content) = fs::read_to_string(entry.path())
                    && let Ok(patch) = serde_json::from_str::<PatchProposal>(&content)
                {
                    patches.push(patch);
                }
            }
        }
        patches.sort_by_key(|p| std::cmp::Reverse(p.created_at));
        patches
    }

    pub fn get_patch(&self, id: &str) -> Option<PatchProposal> {
        let path = self.storage_dir.join(format!("{}.json", id));
        if path.exists()
            && let Ok(content) = fs::read_to_string(&path)
            && let Ok(patch) = serde_json::from_str::<PatchProposal>(&content)
        {
            return Some(patch);
        }
        None
    }

    pub fn save_patch(&self, patch: &PatchProposal) -> Result<()> {
        let path = self.storage_dir.join(format!("{}.json", patch.patch_id));
        let content = serde_json::to_string_pretty(patch)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn generate_patch_proposal(
        &self,
        mission: &crate::mission_control::Mission,
        project: &crate::project_intelligence::ProjectIntelligence,
    ) -> Result<PatchProposal> {
        let mut target_file = "README.md".to_string();

        let goal_lower = mission.raw_goal.to_lowercase();
        if !goal_lower.contains("readme") {
            for f in &project.important_files {
                let f_lower = f.to_lowercase();
                let is_match = goal_lower
                    .split_whitespace()
                    .any(|word| f_lower.contains(word) && word.len() > 3);
                if is_match {
                    target_file = f.clone();
                    break;
                }
            }
        }

        let file_path = project.root_path.join(&target_file);

        // Safety checks
        if crate::repo_map::looks_like_secret_file(&file_path) {
            anyhow::bail!("Refusing to patch sensitive file: {}", target_file);
        }

        let original_content = if file_path.exists() {
            fs::read_to_string(&file_path).unwrap_or_default()
        } else {
            String::new()
        };

        let new_content = if target_file.ends_with(".md") {
            format!(
                "{}\n\n<!-- GOAT Checkpoint: {} -->\n",
                original_content, mission.raw_goal
            )
        } else if target_file.ends_with(".rs") {
            format!("// GOAT: {}\n{}", mission.raw_goal, original_content)
        } else if target_file.ends_with(".ts")
            || target_file.ends_with(".js")
            || target_file.ends_with(".tsx")
        {
            format!("// GOAT: {}\n{}", mission.raw_goal, original_content)
        } else {
            format!("{}\n# GOAT: {}\n", original_content, mission.raw_goal)
        };

        let edit = PatchEdit {
            path: target_file.clone(),
            original_content: original_content.clone(),
            new_content: new_content.clone(),
        };

        // Basic diff preview
        let diff_preview = format!(
            "--- {}\n+++ {}\n@@ ... @@\n+ // GOAT Edit",
            target_file, target_file
        );

        use std::time::SystemTime;
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let diff_lines = diff_preview.lines().count();
        let (_risk_score, risk_level, estimated_impact) =
            assess_patch_risk(&target_file, original_content.is_empty(), diff_lines);

        let suggested_validation = suggest_validation_command(&target_file, project);

        let patch = PatchProposal {
            patch_id: uuid::Uuid::new_v4().to_string()[..8].to_string(),
            mission_id: mission.mission_id.clone(),
            project_id: project.project_id.clone(),
            title: format!("Update {}", target_file),
            summary: format!(
                "Proposing changes to {} based on mission goal.",
                target_file
            ),
            edits: vec![edit],
            diff_preview,
            risk_level,
            estimated_impact,
            checkpoint_required: true,
            suggested_validation,
            status: "proposed".to_string(),
            created_at: now,
            applied_at: None,
            checkpoint_id: None,
        };

        Ok(patch)
    }

    pub fn apply_patch(
        &self,
        patch: &mut PatchProposal,
        project_root: &std::path::Path,
        cp_mgr: Option<&crate::checkpoint::CheckpointManager>,
    ) -> Result<()> {
        // Preflight checks
        for edit in &patch.edits {
            let file_path = project_root.join(&edit.path);

            // Re-verify path containment
            let canonical_root = project_root.canonicalize()?;
            let parent_dir = file_path.parent().unwrap_or(project_root);
            if !parent_dir.exists() {
                fs::create_dir_all(parent_dir)?;
            }
            let canonical_parent = parent_dir.canonicalize()?;
            if !canonical_parent.starts_with(&canonical_root) {
                anyhow::bail!("Path traversal attempt blocked: {}", edit.path);
            }

            // Block sensitive and generated files
            if crate::repo_map::looks_like_secret_file(&file_path) {
                anyhow::bail!("Refusing to patch sensitive file: {}", edit.path);
            }
            let path_str = edit.path.to_lowercase();
            if path_str.contains("node_modules/")
                || path_str.contains("target/")
                || path_str.contains("vendor/")
                || path_str.contains(".git/")
            {
                anyhow::bail!(
                    "Refusing to patch vendor/generated directory: {}",
                    edit.path
                );
            }
        }

        // Checkpoint before apply if required
        if patch.checkpoint_required
            && let Some(mgr) = cp_mgr
        {
            let cp = mgr
                .create_checkpoint(project_root, &format!("Before patch {}", patch.patch_id))
                .context("Failed to create pre-patch checkpoint")?;
            patch.checkpoint_id = Some(cp.id);
        }

        // Apply with rollback on failure
        let apply_result = (|| -> Result<()> {
            for edit in &patch.edits {
                let file_path = project_root.join(&edit.path);
                fs::write(&file_path, &edit.new_content)
                    .with_context(|| format!("Failed to write patched file: {}", edit.path))?;
            }
            Ok(())
        })();

        if let Err(e) = apply_result {
            // Attempt file-level rollback using original content
            for edit in &patch.edits {
                let file_path = project_root.join(&edit.path);
                // We only rewrite if original_content exists or it's not a new file.
                // For simplicity, rewriting original_content is a safe file-level rollback.
                let _ = fs::write(&file_path, &edit.original_content);
            }
            let rollback_msg = " Fallback file-level rollback attempted.";
            anyhow::bail!(
                "Patch application failed.{}\nOriginal error: {}",
                rollback_msg,
                e
            );
        }

        use std::time::SystemTime;
        patch.status = "applied".to_string();
        patch.applied_at = Some(
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.save_patch(patch)?;

        Ok(())
    }
}

// Helper functions for Patch Quality Scoring and Validation
fn assess_patch_risk(path: &str, is_new: bool, diff_lines: usize) -> (u32, String, String) {
    let mut risk_score = 0;
    let path_lower = path.to_lowercase();

    // Impact assessment
    let mut impact = Vec::new();
    if is_new {
        impact.push("New file creation");
    }

    // Check for build/config files
    if path_lower.ends_with("cargo.toml")
        || path_lower.ends_with("package.json")
        || path_lower.contains("webpack")
        || path_lower.contains("vite.config")
        || path_lower.ends_with("tsconfig.json")
    {
        risk_score += 3;
        impact.push("Build/Config file modification");
    }

    // Core application files
    if path_lower.contains("src/main.")
        || path_lower.contains("src/lib.")
        || path_lower.contains("src/index.")
        || path_lower.contains("src/app.")
    {
        risk_score += 2;
        impact.push("Core entry point modified");
    }

    // Security/Auth files
    if path_lower.contains("auth")
        || path_lower.contains("security")
        || path_lower.contains("crypto")
        || path_lower.contains("login")
    {
        risk_score += 3;
        impact.push("Security/Auth component modified");
    }

    // Database / Schema
    if path_lower.contains("schema")
        || path_lower.contains("migration")
        || path_lower.contains("model")
    {
        risk_score += 2;
        impact.push("Database schema/model modified");
    }

    // Size assessment
    if !is_new {
        if diff_lines > 200 {
            risk_score += 3;
            impact.push("Massive modification");
        } else if diff_lines > 50 {
            risk_score += 1;
            impact.push("Large modification");
        } else {
            impact.push("Minor modification");
        }
    }

    let risk_level = if risk_score >= 3 {
        "high".to_string()
    } else if risk_score >= 1 {
        "medium".to_string()
    } else {
        "low".to_string()
    };

    let estimated_impact = if impact.is_empty() {
        "Minimal".to_string()
    } else {
        impact.join(", ")
    };

    (risk_score, risk_level, estimated_impact)
}

fn suggest_validation_command(
    path: &str,
    project: &crate::project_intelligence::ProjectIntelligence,
) -> Option<String> {
    let path_lower = path.to_lowercase();

    if path_lower.ends_with(".rs") {
        return Some("cargo check && cargo test".to_string());
    } else if path_lower.ends_with(".ts") || path_lower.ends_with(".tsx") {
        return Some("npm run build && npm run test".to_string());
    } else if path_lower.ends_with(".go") {
        return Some("go build ./... && go test ./...".to_string());
    }

    // Fallback to project defaults
    project
        .test_commands
        .first()
        .cloned()
        .or_else(|| project.build_commands.first().cloned())
        .or_else(|| Some("Manual review required".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assess_patch_risk() {
        let (score, level, impact) = assess_patch_risk("src/main.rs", false, 60);
        assert!(score >= 3);
        assert_eq!(level, "high");
        assert!(impact.contains("Core entry point modified"));
        assert!(impact.contains("Large modification"));

        let (score2, level2, impact2) = assess_patch_risk("package.json", true, 10);
        assert!(score2 >= 3);
        assert_eq!(level2, "high");
        assert!(impact2.contains("Build/Config file modification"));
        assert!(impact2.contains("New file creation"));

        let (score3, level3, impact3) = assess_patch_risk("src/utils/helpers.rs", false, 5);
        assert_eq!(score3, 0);
        assert_eq!(level3, "low");
        assert_eq!(impact3, "Minor modification");
    }

    #[test]
    fn test_suggest_validation_command() {
        let pi = crate::project_intelligence::ProjectIntelligence {
            project_id: "test".to_string(),
            name: "test".to_string(),
            root_path: std::path::PathBuf::from("."),
            detected_stack: vec![],
            languages: vec![],
            frameworks: vec![],
            package_managers: vec![],
            important_files: vec![],
            available_commands: vec![],
            test_commands: vec!["cargo test".to_string()],
            build_commands: vec!["cargo build".to_string()],
            dev_commands: vec![],
            lint_commands: vec![],
            deploy_commands: vec![],
            readme_summary: String::new(),
            architecture_summary: String::new(),
            last_scanned_at: 0,
            scan_status: "done".to_string(),
            risk_notes: vec![],
            ignored_paths: vec![],
            linked_missions: vec![],
        };

        let cmd1 = suggest_validation_command("src/main.rs", &pi).unwrap();
        assert_eq!(cmd1, "cargo check && cargo test");

        let cmd2 = suggest_validation_command("src/app.tsx", &pi).unwrap();
        assert_eq!(cmd2, "npm run build && npm run test");

        let cmd3 = suggest_validation_command("main.go", &pi).unwrap();
        assert_eq!(cmd3, "go build ./... && go test ./...");

        let cmd4 = suggest_validation_command("README.md", &pi).unwrap();
        assert_eq!(cmd4, "cargo test"); // Fallback to project.test_commands
    }

    #[test]
    fn test_patch_atomicity_rollback() {
        use std::fs;
        use tempfile::tempdir;

        let dir = tempdir().unwrap();
        let file1 = dir.path().join("file1.txt");
        let file2 = dir.path().join("file2.txt");

        fs::write(&file1, "old 1").unwrap();
        fs::write(&file2, "old 2").unwrap();

        // Make a path that will fail when written to (it's a directory)
        let fail_path = dir.path().join("fail_dir");
        fs::create_dir_all(&fail_path).unwrap();

        let mut patch = super::PatchProposal {
            patch_id: "patch-123".to_string(),
            mission_id: "m-1".to_string(),
            project_id: "p-1".to_string(),
            title: "Test Atomicity".to_string(),
            summary: "Test".to_string(),
            edits: vec![
                super::PatchEdit {
                    path: "file1.txt".to_string(),
                    original_content: "old 1".to_string(),
                    new_content: "new 1".to_string(),
                },
                super::PatchEdit {
                    path: "fail_dir".to_string(),
                    original_content: "old 2".to_string(),
                    new_content: "new 2".to_string(),
                },
            ],
            diff_preview: "".to_string(),
            risk_level: "low".to_string(),
            estimated_impact: "".to_string(),
            checkpoint_required: false,
            suggested_validation: None,
            status: "proposed".to_string(),
            created_at: 0,
            applied_at: None,
            checkpoint_id: None,
        };

        let mgr = super::PatchManager::new();
        let res = mgr.apply_patch(&mut patch, dir.path(), None);

        assert!(res.is_err());
        let err_msg = res.unwrap_err().to_string();
        assert!(err_msg.contains("Fallback file-level rollback attempted"));

        let content1 = fs::read_to_string(&file1).unwrap();
        assert_eq!(content1, "old 1");
    }
}
