//! Versioned, local-only snapshot for structured memories and mission records.
//! Configuration, raw conversation files, databases, logs and scheduled jobs are excluded.

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::HashSet;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::memory::MemoryItem;
use crate::mission_control::{Mission, MissionStatus};
use crate::paths::GoatPaths;

const FORMAT: &str = "goat-local-state";
const VERSION: u32 = 1;
const MAX_BYTES: usize = 16 * 1024 * 1024;
const MAX_RECORDS: usize = 10_000;

#[derive(Debug, Subcommand)]
pub enum SnapshotCommand {
    /// Write a private snapshot file. Never replace an existing destination.
    Export { destination: PathBuf },
    /// Restore to a new randomly named profile inside an existing directory.
    Restore { snapshot: PathBuf, parent: PathBuf },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    format: String,
    version: u32,
    memories: Vec<MemoryItem>,
    missions: Vec<Mission>,
}

fn directory_exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(meta.is_dir(), "expected a real directory: {}", path.display());
            Ok(true)
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    ensure!(meta.is_file(), "expected a regular file: {}", path.display());
    ensure!(meta.len() <= limit as u64, "snapshot size limit exceeded");
    let mut bytes = Vec::new();
    File::open(path)?.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= limit, "snapshot size limit exceeded");
    Ok(bytes)
}

/// Reject records that cannot be restored without silently dropping fields.
fn decode<T: DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<T> {
    let value: T = serde_json::from_slice(bytes).map_err(|_| anyhow::anyhow!("invalid snapshot or record schema"))?;
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| anyhow::anyhow!("invalid snapshot JSON"))?;
    ensure!(
        serde_json::to_value(&value)? == raw,
        "unsupported or incomplete record fields"
    );
    Ok(value)
}

fn canonical_uuid(id: &str) -> bool {
    Uuid::parse_str(id).is_ok_and(|parsed| parsed.to_string() == id)
}

fn safe_reference(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && id.len() <= 256
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

// This is a refusal guard for recognisable credentials, not a general-purpose
// secret detector. Snapshot contents are still private and must not be shared
// without review.
fn validate_text(value: &Value) -> Result<()> {
    match value {
        Value::String(text) => {
            let lower = text.to_ascii_lowercase();
            let key_like_word = text
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .any(|word| word.starts_with("sk-") || word.starts_with("gsk_") || word.starts_with("AKIA"));
            let assignments = ["password=", "api_key=", "apikey=", "secret=", "token=", "private_key="];
            ensure!(
                !key_like_word
                    && !text.contains("-----BEGIN")
                    && !assignments.iter().any(|pattern| lower.contains(pattern))
                    && !crate::memory::redact_secrets(text).contains("[REDACTED SECRET]"),
                "possible credential in record; snapshot refused"
            );
        }
        Value::Array(values) => {
            for value in values {
                validate_text(value)?;
            }
        }
        Value::Object(values) => {
            for value in values.values() {
                validate_text(value)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate(snapshot: &Snapshot) -> Result<()> {
    ensure!(
        snapshot.format == FORMAT && snapshot.version == VERSION,
        "unsupported snapshot format or version"
    );
    ensure!(
        snapshot.memories.len() + snapshot.missions.len() <= MAX_RECORDS,
        "snapshot record limit exceeded"
    );
    let mut memory_ids = HashSet::new();
    for memory in &snapshot.memories {
        ensure!(
            canonical_uuid(&memory.memory_id) && memory_ids.insert(&memory.memory_id),
            "invalid or duplicate memory ID"
        );
        ensure!(
            memory.project_id.as_deref().is_none_or(safe_reference)
                && memory.mission_id.as_deref().is_none_or(safe_reference),
            "unsafe memory reference"
        );
    }
    let mut mission_ids = HashSet::new();
    for mission in &snapshot.missions {
        ensure!(
            canonical_uuid(&mission.mission_id) && mission_ids.insert(&mission.mission_id),
            "invalid or duplicate mission ID"
        );
        ensure!(
            mission.linked_project.as_deref().is_none_or(safe_reference),
            "unsafe mission project reference"
        );
        ensure!(
            mission.status != MissionStatus::Running
                && !mission.plan_steps.iter().any(|step| step.status.eq_ignore_ascii_case("running")),
            "running missions must be stopped before snapshot transfer"
        );
    }
    validate_text(&serde_json::to_value(snapshot)?)
}

fn read_local(data_dir: &Path) -> Result<Snapshot> {
    ensure!(directory_exists(data_dir)?, "profile data directory does not exist");
    let mut snapshot = Snapshot {
        format: FORMAT.into(),
        version: VERSION,
        memories: Vec::new(),
        missions: Vec::new(),
    };
    let mut bytes_read = 0;
    let memory_dir = data_dir.join("memory");
    if directory_exists(&memory_dir)? {
        let memory_file = memory_dir.join("memories.jsonl");
        match fs::symlink_metadata(&memory_file) {
            Ok(_) => {
                let bytes = read_file(&memory_file, MAX_BYTES)?;
                bytes_read = bytes.len();
                for line in std::str::from_utf8(&bytes)?.lines().filter(|line| !line.trim().is_empty()) {
                    ensure!(snapshot.memories.len() < MAX_RECORDS, "snapshot record limit exceeded");
                    snapshot.memories.push(decode(line.as_bytes())?);
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
    }
    let missions_dir = data_dir.join("missions");
    if directory_exists(&missions_dir)? {
        for entry in fs::read_dir(&missions_dir)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            ensure!(
                snapshot.memories.len() + snapshot.missions.len() < MAX_RECORDS,
                "snapshot record limit exceeded"
            );
            let bytes = read_file(&path, MAX_BYTES - bytes_read)?;
            bytes_read += bytes.len();
            let mission: Mission = decode(&bytes)?;
            ensure!(
                path.file_stem().and_then(|name| name.to_str()) == Some(mission.mission_id.as_str()),
                "mission file name does not match its ID"
            );
            snapshot.missions.push(mission);
        }
    }
    snapshot.missions.sort_by(|a, b| a.mission_id.cmp(&b.mission_id));
    validate(&snapshot)?;
    Ok(snapshot)
}

/// Never open a pre-existing path for writing.
fn create_private_file(path: &Path) -> Result<File> {
    Ok(OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?)
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = create_private_file(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn export(data_dir: &Path, destination: &Path) -> Result<()> {
    let snapshot = read_local(data_dir)?;
    let bytes = serde_json::to_vec(&snapshot)?;
    ensure!(bytes.len() <= MAX_BYTES, "snapshot size limit exceeded");
    let parent = destination.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    ensure!(directory_exists(parent)?, "snapshot destination parent does not exist");

    let temp = parent.join(format!(".goat-snapshot-{}.tmp", Uuid::new_v4()));
    let mut file = create_private_file(&temp)?;
    let result = (|| -> Result<()> {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        // Atomic publish, with no replacement even if the destination appears
        // between validation and publication.
        fs::hard_link(&temp, destination).context("publish snapshot (destination must not exist)")?;
        Ok(())
    })();
    let _ = fs::remove_file(&temp);
    result
}

fn restore(source: &Path, parent: &Path) -> Result<PathBuf> {
    let bytes = read_file(source, MAX_BYTES)?;
    let snapshot: Snapshot = decode(&bytes)?;
    validate(&snapshot)?;
    ensure!(directory_exists(parent)?, "restore parent must be an existing directory");

    let root = parent.join(format!("goat-restored-{}", Uuid::new_v4()));
    DirBuilder::new().mode(0o700).create(&root)?;
    let result = (|| -> Result<()> {
        let data_dir = root.join("data/goat");
        let memory_dir = data_dir.join("memory");
        let missions_dir = data_dir.join("missions");
        fs::create_dir_all(&memory_dir)?;
        fs::create_dir_all(&missions_dir)?;

        let mut memory_file = create_private_file(&memory_dir.join("memories.jsonl"))?;
        for memory in snapshot.memories {
            serde_json::to_writer(&mut memory_file, &memory)?;
            writeln!(memory_file)?;
        }
        memory_file.sync_all()?;

        for mission in snapshot.missions {
            let path = missions_dir.join(format!("{}.json", mission.mission_id));
            write_private(&path, &serde_json::to_vec_pretty(&mission)?)?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        // Only our newly created, private root is cleaned. Never touch an
        // existing user's profile or overwrite an existing destination.
        let _ = fs::remove_dir_all(&root);
        return Err(error).context("restore incomplete; no profile published");
    }
    Ok(root)
}

pub fn handle(action: &SnapshotCommand, paths: &GoatPaths) -> Result<()> {
    match action {
        SnapshotCommand::Export { destination } => {
            export(&paths.data_dir, destination)?;
            println!("Snapshot written: {}", destination.display());
            println!("Private structured memories and mission records only.");
        }
        SnapshotCommand::Restore { snapshot, parent } => {
            let root = restore(snapshot, parent)?;
            println!("Restored profile: {}", root.display());
        }
    }
    Ok(())
}
