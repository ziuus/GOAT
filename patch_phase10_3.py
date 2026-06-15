import os
import re

# 1. Update src/extensions.rs

ext_file = "src/extensions.rs"
with open(ext_file, "r") as f:
    ext_src = f.read()

audit_struct = """
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionAudit {
    pub id: String,
    pub path: Option<String>,
    pub manifest_validity: String,
    pub status: ExtensionStatus,
    pub risk_level: ExtensionRiskLevel,
    pub capabilities_count: usize,
    pub unsafe_paths: Vec<String>,
    pub suspicious_commands: Vec<String>,
    pub missing_files: Vec<String>,
    pub permission_warnings: Vec<String>,
    pub secret_metadata_warnings: Vec<String>,
    pub final_status: String,
}
"""

if "pub struct ExtensionAudit" not in ext_src:
    ext_src = ext_src.replace("pub struct ExtensionManager", audit_struct + "\npub struct ExtensionManager")

audit_impl = """
    pub fn audit(&self, id: &str) -> Result<ExtensionAudit> {
        let entry = self.entries.get(id).ok_or_else(|| anyhow!("Extension not found"))?;
        let manifest = &entry.manifest;
        let mut unsafe_paths = Vec::new();
        let mut suspicious_commands = Vec::new();
        let mut missing_files = Vec::new();
        let mut permission_warnings = Vec::new();
        let mut secret_metadata_warnings = Vec::new();

        let capabilities_count = manifest.skills.len() 
            + manifest.mcp_servers.len() 
            + manifest.validation_recipes.len() 
            + manifest.tools.len();

        let check_path = |p: &str, kind: &str, unsafe_paths: &mut Vec<String>| {
            if p.contains("..") || p.starts_with('/') {
                unsafe_paths.push(format!("{}: {}", kind, p));
            }
        };

        for s in &manifest.skills {
            check_path(&s.path, "skill", &mut unsafe_paths);
        }
        for v in &manifest.validation_recipes {
            check_path(&v.path, "validation", &mut unsafe_paths);
        }

        // Improve risk scoring based on command content
        let suspicious_patterns = ["rm", "sudo", "curl", "wget", "nc", "npm", "cargo", "apt", "brew"];
        for t in &manifest.tools {
            if let Some(cmd) = &t.command {
                for pat in suspicious_patterns.iter() {
                    if cmd.contains(pat) || cmd.contains('|') || cmd.contains(';') || cmd.contains('&') {
                        suspicious_commands.push(format!("tool {}: {}", t.id, pat));
                    }
                }
            }
        }

        // Check secret metadata
        let secret_keywords = [".env", "key", "token", "credential", "secret", "password"];
        for m in &manifest.mcp_servers {
            for arg in &m.args {
                for kw in secret_keywords.iter() {
                    if arg.to_lowercase().contains(kw) {
                        secret_metadata_warnings.push(format!("mcp {}: arg contains '{}'", m.id, kw));
                    }
                }
            }
        }

        if let Some(p) = &entry.installed_path {
            if !p.exists() {
                missing_files.push("installed directory missing".to_string());
            } else {
                for s in &manifest.skills {
                    if !p.join(&s.path).exists() {
                        missing_files.push(format!("missing skill: {}", s.path));
                    }
                }
            }
        }

        let mut final_status = "safe".to_string();
        if !unsafe_paths.is_empty() || !missing_files.is_empty() || entry.status == ExtensionStatus::Invalid {
            final_status = "invalid".to_string();
        } else if entry.status == ExtensionStatus::Blocked {
            final_status = "blocked".to_string();
        } else if !suspicious_commands.is_empty() || !secret_metadata_warnings.is_empty() || manifest.extension.risk_level == ExtensionRiskLevel::High || manifest.extension.risk_level == ExtensionRiskLevel::Critical {
            final_status = "warning".to_string();
        }

        Ok(ExtensionAudit {
            id: id.to_string(),
            path: entry.installed_path.as_ref().map(|p| p.to_string_lossy().to_string()),
            manifest_validity: if final_status == "invalid" { "invalid".to_string() } else { "valid".to_string() },
            status: entry.status.clone(),
            risk_level: manifest.extension.risk_level.clone(),
            capabilities_count,
            unsafe_paths,
            suspicious_commands,
            missing_files,
            permission_warnings,
            secret_metadata_warnings,
            final_status,
        })
    }

    pub fn audit_all(&self) -> Vec<ExtensionAudit> {
        self.entries.keys().filter_map(|id| self.audit(id).ok()).collect()
    }
"""

if "pub fn audit(" not in ext_src:
    ext_src = ext_src.replace("pub fn doctor(&self) -> Result<Vec<String>> {", audit_impl + "\n    pub fn doctor(&self) -> Result<Vec<String>> {")

# Modify enable to run audit
enable_impl_old = """    pub fn enable(&mut self, id: &str) -> Result<()> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or_else(|| anyhow!("Extension not found"))?;
        if entry.status == ExtensionStatus::Enabled {
            return Ok(());
        }
        entry.status = ExtensionStatus::Enabled;
        self.save_registry()?;
        Ok(())
    }"""

enable_impl_new = """    pub fn enable(&mut self, id: &str) -> Result<()> {
        let audit = self.audit(id)?;
        if audit.final_status == "invalid" {
            let entry = self.entries.get_mut(id).unwrap();
            entry.status = ExtensionStatus::Invalid;
            self.save_registry()?;
            return Err(anyhow!("Cannot enable extension: it is invalid/unsafe"));
        }
        
        let entry = self.entries.get_mut(id).unwrap();
        if entry.status == ExtensionStatus::Enabled {
            return Ok(());
        }
        entry.status = ExtensionStatus::Enabled;
        self.save_registry()?;
        Ok(())
    }"""

ext_src = ext_src.replace(enable_impl_old, enable_impl_new)

with open(ext_file, "w") as f:
    f.write(ext_src)

# 2. Update cli.rs
cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

if "Command::Extensions {" in cli_src:
    # Just need to make sure handle_extensions_command inside cli.rs is updated or created.
    pass

# We will write a small CLI patch
print("Extensions patched.")
