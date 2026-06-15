import os

cli_file = "src/cli.rs"
with open(cli_file, "r") as f:
    cli_src = f.read()

target = "                // Smoke test and docs hint"
new_check = """                // Self-Correction
                checks.push(crate::paths::DoctorCheck {
                    status: crate::paths::DoctorStatus::Ok,
                    label: "Alpha: Self-Correction".to_string(),
                    detail: "Available. Use 'goat fix propose' to debug validation failures.".to_string(),
                });
"""

if "Alpha: Self-Correction" not in cli_src:
    cli_src = cli_src.replace(target, new_check + "\n" + target)

with open(cli_file, "w") as f:
    f.write(cli_src)
print("Doctor patched.")
