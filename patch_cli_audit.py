import os

cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

# 1. Update enable
enable_old = """        "enable" => {
            if args.is_empty() {
                println!("Usage: goat extension enable <id>");
                return Ok(());
            }
            let id = &args[0];
            if let Some(entry) = manager.get(id) {
                let risk = &entry.manifest.extension.risk_level;
                if risk == &ExtensionRiskLevel::High || risk == &ExtensionRiskLevel::Critical {
                    use std::io::{self, Write};
                    println!("WARNING: This extension has a risk level of {:?}.", risk);
                    print!("Are you sure you want to enable it? [y/N]: ");
                    io::stdout().flush()?;
                    let mut input = String::new();
                    if io::stdin().read_line(&mut input).is_err()
                        || !input.trim().eq_ignore_ascii_case("y")
                    {
                        println!("Enable cancelled.");
                        return Ok(());
                    }
                }
                match manager.enable(id) {
                    Ok(_) => println!("Successfully enabled {}.", id),
                    Err(e) => println!("Error enabling: {}", e),
                }
            } else {
                println!("Extension not found: {}", id);
            }
        }"""

enable_new = """        "enable" => {
            if args.is_empty() {
                println!("Usage: goat extension enable <id>");
                return Ok(());
            }
            let id = &args[0];
            
            // Run audit before enable
            let audit = match manager.audit(id) {
                Ok(a) => a,
                Err(e) => {
                    println!("Error auditing extension: {}", e);
                    return Ok(());
                }
            };
            
            if audit.final_status == "invalid" {
                println!("ERROR: Extension is INVALID and cannot be enabled.");
                return Ok(());
            }
            
            if audit.final_status == "warning" || audit.risk_level == ExtensionRiskLevel::High || audit.risk_level == ExtensionRiskLevel::Critical {
                use std::io::{self, Write};
                println!("WARNING: This extension has a status of {} (Risk: {:?}).", audit.final_status, audit.risk_level);
                if !audit.suspicious_commands.is_empty() {
                    println!("Suspicious commands: {:?}", audit.suspicious_commands);
                }
                if !audit.secret_metadata_warnings.is_empty() {
                    println!("Secret metadata warnings: {:?}", audit.secret_metadata_warnings);
                }
                print!("Are you sure you want to enable it? [y/N]: ");
                io::stdout().flush()?;
                let mut input = String::new();
                if io::stdin().read_line(&mut input).is_err()
                    || !input.trim().eq_ignore_ascii_case("y")
                {
                    println!("Enable cancelled.");
                    return Ok(());
                }
            }
            
            match manager.enable(id) {
                Ok(_) => println!("Successfully enabled {}.", id),
                Err(e) => println!("Error enabling: {}", e),
            }
        }"""

cli_src = cli_src.replace(enable_old, enable_new)

# 2. Add audit and audit-all
audit_cases = """        "audit" => {
            if args.is_empty() {
                println!("Usage: goat extension audit <id>");
                return Ok(());
            }
            let id = &args[0];
            match manager.audit(id) {
                Ok(a) => {
                    println!("--- Extension Audit: {} ---", a.id);
                    println!("Status: {:?}", a.status);
                    println!("Final Audit Status: {}", a.final_status);
                    println!("Risk Level: {:?}", a.risk_level);
                    println!("Manifest Validity: {}", a.manifest_validity);
                    println!("Capabilities Count: {}", a.capabilities_count);
                    if !a.unsafe_paths.is_empty() {
                        println!("Unsafe Paths: {:?}", a.unsafe_paths);
                    }
                    if !a.missing_files.is_empty() {
                        println!("Missing Files: {:?}", a.missing_files);
                    }
                    if !a.suspicious_commands.is_empty() {
                        println!("Suspicious Commands: {:?}", a.suspicious_commands);
                    }
                    if !a.secret_metadata_warnings.is_empty() {
                        println!("Secret Metadata Warnings: {:?}", a.secret_metadata_warnings);
                    }
                }
                Err(e) => println!("Audit error: {}", e),
            }
        }
        "audit-all" => {
            let audits = manager.audit_all();
            println!("--- All Extensions Audit ---");
            for a in audits {
                println!("{}: {}", a.id, a.final_status);
            }
        }"""

if '"audit" =>' not in cli_src:
    cli_src = cli_src.replace('"remove" => {', audit_cases + '\n        "remove" => {')

# 3. Add to doctor alpha in handle_subcommand
doctor_old = """                // Check capability registry
                let reg_path = paths
                    .data_dir
                    .join("capabilities")
                    .join("capabilities.json");
                if reg_path.exists() {
                    checks.push(crate::paths::DoctorCheck {
                        status: crate::paths::DoctorStatus::Ok,
                        label: "Alpha: Extension Registry".to_string(),
                        detail: "Capability registry file exists".to_string(),
                    });
                } else {
                    checks.push(crate::paths::DoctorCheck {
                        status: crate::paths::DoctorStatus::Warn,
                        label: "Alpha: Extension Registry".to_string(),
                        detail: "Capability registry file not found. Run 'goat extension install' or manually register.".to_string(),
                    });
                }"""

doctor_new = doctor_old + """
                // Installed / Enabled count + Audit hint
                if let Ok(manager) = crate::extensions::ExtensionManager::new(&paths.data_dir) {
                    let all = manager.list();
                    let enabled_count = all.iter().filter(|e| e.status == crate::extensions::ExtensionStatus::Enabled).count();
                    checks.push(crate::paths::DoctorCheck {
                        status: crate::paths::DoctorStatus::Info,
                        label: "Alpha: Extensions".to_string(),
                        detail: format!("{} installed, {} enabled. Run 'goat extension audit-all' for safety checks.", all.len(), enabled_count),
                    });
                }
"""

if "Alpha: Extensions" not in cli_src:
    cli_src = cli_src.replace(doctor_old, doctor_new)

with open(cli_file, "w") as f:
    f.write(cli_src)
print("cli patched.")
