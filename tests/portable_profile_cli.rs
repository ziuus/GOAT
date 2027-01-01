#![cfg(target_os = "linux")]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn goat_output(home: &Path, profile: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_goat"))
        .env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", profile.join("config"))
        .env("XDG_DATA_HOME", profile.join("data"))
        .current_dir(home)
        .args(args)
        .output()
        .expect("run compiled GOAT")
}

fn goat(home: &Path, profile: &Path, args: &[&str]) -> String {
    let output = goat_output(home, profile, args);
    assert!(
        output.status.success(),
        "GOAT command {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 stdout")
}

#[test]
fn isolated_linux_profiles_keep_memory_across_processes() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("synthetic-home");
    let first = tmp.path().join("profile-a");
    let second = tmp.path().join("profile-b");

    // An existing home config must not be read or replaced by a new profile.
    let legacy = home.join(".config/goat/goat.toml");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    let sentinel = "synthetic sentinel (not TOML)";
    fs::write(&legacy, sentinel).unwrap();

    let config = first.join("config/goat/goat.toml");
    let data = first.join("data/goat");
    assert_eq!(
        goat(&home, &first, &["config-path"]).trim(),
        config.to_str().unwrap()
    );
    assert!(config.is_file());
    assert_eq!(
        goat(&home, &first, &["data-path"]).trim(),
        data.to_str().unwrap()
    );

    let message = "fixture blue triangles for profile A";
    let result = goat(
        &home,
        &first,
        &["memory", "add", "--scope", "system", "--text", message],
    );
    let id = result
        .trim()
        .strip_prefix("Added structured memory: ")
        .expect("CLI returns a memory ID");
    assert!(!id.is_empty());

    // Every call above and below starts a new compiled CLI process.
    let reopened = goat(&home, &first, &["memory", "show", id]);
    assert!(reopened.contains(message));
    assert!(goat(&home, &first, &["memory", "search", "blue triangles"]).contains(id));
    assert!(data.join("memory/memories.jsonl").is_file());
    assert!(data.join("MEMORY.md").is_file());
    assert!(data.join("USER.md").is_file());

    // A second profile cannot see profile A's synthetic memory.
    let isolated = goat(&home, &second, &["memory", "search", "blue triangles"]);
    assert!(isolated.contains("No matches found"));
    assert!(!isolated.contains(id));
    assert!(goat(&home, &first, &["memory", "show", id]).contains(message));
    assert_eq!(fs::read_to_string(&legacy).unwrap(), sentinel);
    assert!(!home.join(".local/share/goat").exists());
}

#[test]
fn mission_cli_plans_locally_and_reopens_in_the_same_profile() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("synthetic-home");
    let first = tmp.path().join("profile-a");
    let second = tmp.path().join("profile-b");
    fs::create_dir_all(&home).unwrap();
    let mission_dir = first.join("data/goat/missions");

    for args in [
        vec!["mission", "plan"],
        vec!["mission", "new", " "],
        vec!["mission", "unsupported"],
        vec!["mission", "status", "Extra"],
    ] {
        let invalid = goat_output(&home, &first, &args);
        assert!(!invalid.status.success(), "{args:?}");
        assert!(!String::from_utf8_lossy(&invalid.stdout).contains("Created Mission"));
        assert!(!mission_dir.exists());
    }

    let goal = "Document fixture blue triangle setup";
    let result = goat(&home, &first, &["mission", "plan", goal]);
    assert!(result.contains("Created Mission"));
    assert!(result.contains("No agents or steps have been started"));
    let entries: Vec<_> = fs::read_dir(&mission_dir).unwrap().collect();
    assert_eq!(entries.len(), 1);
    let path = entries.into_iter().next().unwrap().unwrap().path();
    let record: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(record["raw_goal"], goal);
    assert_eq!(record["status"], "planned");
    assert_eq!(record["progress"], 0);
    let steps = record["plan_steps"].as_array().unwrap();
    assert!(!steps.is_empty());
    assert!(steps.iter().all(|step| step["status"] == "pending"));

    let status = goat(&home, &first, &["mission", "status"]);
    assert!(status.contains(goal));
    assert!(status.contains("Progress: 0%"));
    assert!(goat(&home, &second, &["mission", "status"]).contains("No active missions"));
    assert!(!home.join(".local/share/goat/missions").exists());

    for alias in ["create", "new"] {
        let created = goat(&home, &first, &["mission", alias, "Fixture alias goal"]);
        assert!(created.contains("Created Mission"));
    }
    assert_eq!(fs::read_dir(&mission_dir).unwrap().count(), 3);
}

#[test]
fn mission_cli_reports_persistence_failure_without_claiming_success() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("synthetic-home");
    let profile = tmp.path().join("profile");
    fs::create_dir_all(&home).unwrap();
    let blocked = profile.join("data/goat/missions");
    fs::create_dir_all(blocked.parent().unwrap()).unwrap();
    fs::write(&blocked, "fixture blocker").unwrap();
    let output = goat_output(
        &home,
        &profile,
        &["mission", "plan", "Fixture blocked mission store"],
    );
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("Created Mission"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("create missions directory"));
    assert_eq!(fs::read_to_string(blocked).unwrap(), "fixture blocker");
}
