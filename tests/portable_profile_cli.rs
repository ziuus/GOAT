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

fn json_file(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn json_lines(path: &Path) -> Vec<serde_json::Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn snapshot_roundtrip_restores_only_selected_state_into_fresh_profiles() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("synthetic-home");
    let profile = tmp.path().join("source-profile");
    fs::create_dir_all(&home).unwrap();
    let memory = "fixture violet triangles";
    let mission = "Document fixture triangle arrangement";
    let added = goat(
        &home,
        &profile,
        &["memory", "add", "--scope", "system", "--text", memory],
    );
    let memory_id = added.trim().strip_prefix("Added structured memory: ").unwrap();
    let planned = goat(&home, &profile, &["mission", "plan", mission]);
    let mission_id = planned
        .lines()
        .find_map(|line| line.trim().strip_prefix("ID: "))
        .unwrap();

    // All other files are decoys; the snapshot must not inspect or copy them.
    let data = profile.join("data/goat");
    let excluded = "synthetic excluded payload";
    fs::write(data.join("goat.db"), excluded).unwrap();
    fs::write(data.join("scheduled_jobs.json"), excluded).unwrap();
    fs::write(data.join("USER.md"), excluded).unwrap();
    fs::write(data.join("MEMORY.md"), excluded).unwrap();
    let config = profile.join("config/goat/goat.toml");
    fs::write(&config, excluded).unwrap();

    let snapshot = tmp.path().join("snapshot.json");
    let args = ["snapshot", "export", snapshot.to_str().unwrap()];
    assert!(goat(&home, &profile, &args).contains("Snapshot written:"));
    let bundle = fs::read(&snapshot).unwrap();
    assert!(!String::from_utf8_lossy(&bundle).contains(excluded));
    let parsed = json_file(&snapshot);
    assert_eq!(parsed["format"], "goat-local-state");
    assert_eq!(parsed["version"], 1);
    assert_eq!(parsed["memories"].as_array().unwrap().len(), 1);
    assert_eq!(parsed["missions"].as_array().unwrap().len(), 1);
    assert_eq!(snapshot.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert!(!goat_output(&home, &profile, &args).status.success());
    assert_eq!(fs::read(&snapshot).unwrap(), bundle);

    let parent = tmp.path().join("restores");
    fs::create_dir(&parent).unwrap();
    let args = [
        "snapshot",
        "restore",
        snapshot.to_str().unwrap(),
        parent.to_str().unwrap(),
    ];
    let first = goat(&home, &profile, &args);
    let restored = std::path::PathBuf::from(first.trim().strip_prefix("Restored profile: ").unwrap());
    let second = goat(&home, &profile, &args);
    let other = std::path::PathBuf::from(second.trim().strip_prefix("Restored profile: ").unwrap());
    assert_ne!(restored, other);
    assert_eq!(restored.parent().unwrap(), parent);
    assert_eq!(restored.metadata().unwrap().permissions().mode() & 0o777, 0o700);

    let restored_data = restored.join("data/goat");
    assert_eq!(
        json_lines(&data.join("memory/memories.jsonl")),
        json_lines(&restored_data.join("memory/memories.jsonl"))
    );
    let record = format!("missions/{mission_id}.json");
    assert_eq!(json_file(&data.join(&record)), json_file(&restored_data.join(record)));
    for name in ["goat.db", "scheduled_jobs.json", "USER.md", "MEMORY.md", "logs"] {
        assert!(!restored_data.join(name).exists(), "unexpected {name}");
    }
    assert!(!restored.join("config").exists());
    assert_eq!(fs::read_to_string(&config).unwrap(), excluded);

    // Reopening the restored profile launches another actual compiled CLI
    // process, now building a fresh config in the restored profile.
    assert!(goat(&home, &restored, &["memory", "show", memory_id]).contains(memory));
    assert!(goat(&home, &restored, &["mission", "status"]).contains(mission));
}

#[test]
fn snapshot_rejects_corrupt_duplicate_unsafe_and_occupied_paths() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("synthetic-home");
    let profile = tmp.path().join("source-profile");
    let parent = tmp.path().join("restores");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir(&parent).unwrap();
    goat(&home, &profile, &["memory", "add", "--text", "Fixture alpha memory"]);
    goat(&home, &profile, &["mission", "plan", "Fixture alpha plan"]);
    let snapshot = tmp.path().join("source.json");
    goat(&home, &profile, &["snapshot", "export", snapshot.to_str().unwrap()]);
    let valid = json_file(&snapshot);
    let invalid = tmp.path().join("invalid.json");
    let restore = [
        "snapshot", "restore", invalid.to_str().unwrap(), parent.to_str().unwrap()
    ];

    fs::write(&invalid, b"{ not JSON").unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    bad["version"] = serde_json::json!(2);
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    bad["unexpected"] = serde_json::json!("fixture");
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    let duplicate = bad["memories"][0].clone();
    bad["memories"].as_array_mut().unwrap().push(duplicate);
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    bad["missions"][0]["mission_id"] = serde_json::json!("../fixture");
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    bad["memories"][0]["project_id"] = serde_json::json!("../fixture");
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    bad["missions"][0]["status"] = serde_json::json!("running");
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!goat_output(&home, &profile, &restore).status.success());

    let mut bad = valid.clone();
    bad["memories"][0]["content"] = serde_json::json!("password=synthetic-fixture");
    fs::write(&invalid, serde_json::to_vec(&bad).unwrap()).unwrap();
    let result = goat_output(&home, &profile, &restore);
    assert!(!result.status.success());
    assert!(!String::from_utf8_lossy(&result.stderr).contains("synthetic-fixture"));
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 0);

    let occupied = tmp.path().join("occupied");
    fs::write(&occupied, "fixture existing").unwrap();
    assert!(!goat_output(
        &home, &profile, &["snapshot", "restore", snapshot.to_str().unwrap(), occupied.to_str().unwrap()]
    ).status.success());
    assert_eq!(fs::read_to_string(&occupied).unwrap(), "fixture existing");
    assert!(!goat_output(
        &home, &profile, &["snapshot", "export", occupied.to_str().unwrap()]
    ).status.success());
    assert_eq!(fs::read_to_string(&occupied).unwrap(), "fixture existing");

    // Reject source symlinks rather than following them out of the profile.
    let linked_profile = tmp.path().join("linked-profile");
    let mem_dir = linked_profile.join("data/goat/memory");
    fs::create_dir_all(&mem_dir).unwrap();
    symlink(&occupied, mem_dir.join("memories.jsonl")).unwrap();
    let output = tmp.path().join("must-not-exist.json");
    assert!(!goat_output(
        &home, &linked_profile, &["snapshot", "export", output.to_str().unwrap()]
    ).status.success());
    assert!(!output.exists());
    assert_eq!(fs::read_to_string(&occupied).unwrap(), "fixture existing");
}
