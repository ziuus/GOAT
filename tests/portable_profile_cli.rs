#![cfg(target_os = "linux")]

use std::fs;
use std::path::Path;
use std::process::Command;

fn goat(home: &Path, profile: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_goat"))
        .env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", profile.join("config"))
        .env("XDG_DATA_HOME", profile.join("data"))
        .current_dir(home)
        .args(args)
        .output()
        .expect("run compiled GOAT");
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
