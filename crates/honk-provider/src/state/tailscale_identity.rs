//! Dedicated, schema-free Tailscale node identity file storage (`<root>/state/tailscale/<sha256>.identity.json`),
//! read-only `.bak` recovery, and inspection helpers.
//!
//! Node identity keys are irreplaceable — losing them silently registers a duplicate Tailscale node
//! with a new tailnet IP. Keeping them in a frozen JSON envelope decoupled from `honk.db`'s
//! `SCHEMA_VERSION` lets an instance survive cache DB rebuilds, upgrades, and rollbacks intact.

use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use honk_platform::secure_fs::{self, LockMode, SecureDir, SecureFsError};
use rusqlite::{OpenFlags, OptionalExtension as _};
use sha2::{Digest as _, Sha256};

use super::{
    APPLICATION_ID, BUSY_TIMEOUT, DB_FILE, Refusal, STATE_DIR, StateError,
    TailscalePublicKeySummary, Target, map_fs_err, open_checked, parse_schema_backup_version,
    pragma, sql, summarize_identity_record,
};

pub const TAILSCALE_DIR: &str = "tailscale";
pub const IDENTITY_FILE_VERSION: u32 = 1;
pub const IDENTITY_FILE_SUFFIX: &str = ".identity.json";
/// Matches `tailscale_state`'s `CHECK (length(record) <= 65536)` ceiling plus envelope overhead.
pub const MAX_IDENTITY_FILE_BYTES: usize = 65_536;
const CORRUPT_DB_FILE: &str = "honk.db.corrupt";

/// Persisted Tailscale identity bytes paired with their Unix-second `updated_at` timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailscaleIdentityRecord {
    pub updated_at: i64,
    pub record: Vec<u8>,
}

/// Errors returned when reading or writing a dedicated Tailscale identity file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TailscaleIdentityFileError {
    #[error("tailscale identity path is unsafe: {0}")]
    Unsafe(Refusal),
    #[error("tailscale identity file is corrupt: {0}")]
    Corrupt(String),
    #[error("tailscale identity file I/O failed: {0}")]
    Io(String),
}

/// Result of scanning `<root>/state/honk.db.v*.bak` backups for a Tailscale instance identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRecoveryResult {
    /// Whether at least one `honk.db.v*.bak` entry existed in `<root>/state/`.
    pub found_any_backup: bool,
    /// First valid `(backup_filename, record)` recovered (newest schema version first).
    pub recovered: Option<(String, TailscaleIdentityRecord)>,
}

/// Presence of prior `honk.db` state artifacts under `<root>/state/`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PriorDbEvidence {
    pub has_db_file: bool,
    pub has_corrupt_copy: bool,
    pub has_schema_backup: bool,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct IdentityEnvelope {
    version: u32,
    name: String,
    updated_at: i64,
    identity: serde_json::Value,
}

/// Returns `<sha256-hex-of-instance-name>.identity.json`.
pub fn tailscale_identity_filename(name: &str) -> String {
    use std::fmt::Write as _;

    let digest = Sha256::digest(name.as_bytes());
    let mut hex = String::with_capacity(64 + IDENTITY_FILE_SUFFIX.len());
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex.push_str(IDENTITY_FILE_SUFFIX);
    hex
}

/// Returns `<root>/state/tailscale/<sha256-hex-of-instance-name>.identity.json`.
pub fn tailscale_identity_path(root: &Path, name: &str) -> PathBuf {
    root.join(STATE_DIR)
        .join(TAILSCALE_DIR)
        .join(tailscale_identity_filename(name))
}

fn map_identity_fs_err(target: Target, error: SecureFsError) -> TailscaleIdentityFileError {
    match map_fs_err(target, error) {
        StateError::Unsafe(refusal) => TailscaleIdentityFileError::Unsafe(refusal),
        _ => TailscaleIdentityFileError::Io(error.to_string()),
    }
}

fn read_verified_file(
    dir: &SecureDir,
    filename: &str,
) -> Result<Option<Vec<u8>>, TailscaleIdentityFileError> {
    let identity = match dir.inspect_file(filename, false) {
        Ok(id) => id,
        Err(SecureFsError::NotFound) => return Ok(None),
        Err(error) => return Err(map_identity_fs_err(Target::TailscaleIdentity, error)),
    };
    let path = dir
        .resolved_path()
        .map_err(|error| map_identity_fs_err(Target::TailscaleDir, error))?
        .join(filename);

    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(libc::O_NOFOLLOW);
    }
    let file = opts.open(&path).map_err(|error| {
        #[cfg(unix)]
        if error.raw_os_error() == Some(libc::ELOOP) {
            return TailscaleIdentityFileError::Unsafe(Refusal::new(
                Target::TailscaleIdentity,
                super::Rule::Symlink,
            ));
        }
        TailscaleIdentityFileError::Io(error.kind().to_string())
    })?;
    secure_fs::verify_path_identity(&path, identity)
        .map_err(|error| map_identity_fs_err(Target::TailscaleIdentity, error))?;

    let mut bytes = Vec::new();
    let cap = (MAX_IDENTITY_FILE_BYTES as u64) + 1;
    file.take(cap)
        .read_to_end(&mut bytes)
        .map_err(|error| TailscaleIdentityFileError::Io(error.kind().to_string()))?;
    if bytes.len() > MAX_IDENTITY_FILE_BYTES {
        return Err(TailscaleIdentityFileError::Corrupt(format!(
            "identity file exceeds maximum size of {MAX_IDENTITY_FILE_BYTES} bytes"
        )));
    }
    Ok(Some(bytes))
}

fn parse_envelope(
    bytes: &[u8],
    expected_name: Option<&str>,
) -> Result<(String, TailscaleIdentityRecord), TailscaleIdentityFileError> {
    let envelope: IdentityEnvelope = serde_json::from_slice(bytes).map_err(|err| {
        TailscaleIdentityFileError::Corrupt(format!("invalid JSON envelope: {err}"))
    })?;
    if envelope.version != IDENTITY_FILE_VERSION {
        return Err(TailscaleIdentityFileError::Corrupt(format!(
            "unsupported identity envelope version {}",
            envelope.version
        )));
    }
    if envelope.name.is_empty() {
        return Err(TailscaleIdentityFileError::Corrupt(
            "identity envelope has empty instance name".to_owned(),
        ));
    }
    if let Some(expected) = expected_name
        && envelope.name != expected
    {
        return Err(TailscaleIdentityFileError::Corrupt(format!(
            "identity envelope name '{}' does not match expected instance '{}'",
            envelope.name, expected
        )));
    }
    if !envelope.identity.is_object() {
        return Err(TailscaleIdentityFileError::Corrupt(
            "identity envelope 'identity' field must be a JSON object".to_owned(),
        ));
    }
    let record = serde_json::to_vec(&envelope.identity).map_err(|err| {
        TailscaleIdentityFileError::Corrupt(format!("failed to encode identity payload: {err}"))
    })?;
    Ok((
        envelope.name,
        TailscaleIdentityRecord {
            updated_at: envelope.updated_at,
            record,
        },
    ))
}

/// Loads the dedicated identity file `<root>/state/tailscale/<sha256>.identity.json` for `name`.
///
/// Returns `Ok(None)` only when `state/`, `state/tailscale/`, or the target file genuinely does
/// not exist. Symlinks, non-regular files, loose permissions, foreign ownership, and corrupt
/// contents are returned as typed errors so callers fail closed rather than silently regenerating.
pub fn load_tailscale_identity_file(
    root: &Path,
    name: &str,
) -> Result<Option<TailscaleIdentityRecord>, TailscaleIdentityFileError> {
    let state_dir = match SecureDir::open_child(root, STATE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => return Ok(None),
        Err(error) => return Err(map_identity_fs_err(Target::StateDir, error)),
    };
    let state_path = state_dir
        .resolved_path()
        .map_err(|error| map_identity_fs_err(Target::StateDir, error))?;
    let ts_dir = match SecureDir::open_child(&state_path, TAILSCALE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => return Ok(None),
        Err(error) => return Err(map_identity_fs_err(Target::TailscaleDir, error)),
    };
    let filename = tailscale_identity_filename(name);
    let Some(bytes) = read_verified_file(&ts_dir, &filename)? else {
        return Ok(None);
    };
    let (_, rec) = parse_envelope(&bytes, Some(name))?;
    Ok(Some(rec))
}

/// Atomically writes `<root>/state/tailscale/<sha256>.identity.json` with private permissions
/// (`0700` dirs, `0600` file via `honk_platform::secure_fs::write_atomic` + directory sync),
/// refusing symlinks/non-regular files/loose permissions, and re-reads + parse-verifies the file.
pub fn save_tailscale_identity_file(
    root: &Path,
    name: &str,
    updated_at: i64,
    identity_json: &[u8],
) -> Result<(), TailscaleIdentityFileError> {
    let identity_value: serde_json::Value =
        serde_json::from_slice(identity_json).map_err(|err| {
            TailscaleIdentityFileError::Corrupt(format!(
                "cannot write invalid identity JSON: {err}"
            ))
        })?;
    if !identity_value.is_object() {
        return Err(TailscaleIdentityFileError::Corrupt(
            "cannot write non-object identity JSON".to_owned(),
        ));
    }
    let envelope = IdentityEnvelope {
        version: IDENTITY_FILE_VERSION,
        name: name.to_owned(),
        updated_at,
        identity: identity_value,
    };
    let encoded = serde_json::to_vec(&envelope).map_err(|err| {
        TailscaleIdentityFileError::Corrupt(format!("failed to serialize identity envelope: {err}"))
    })?;
    if encoded.len() > MAX_IDENTITY_FILE_BYTES {
        return Err(TailscaleIdentityFileError::Corrupt(format!(
            "serialized identity envelope exceeds {MAX_IDENTITY_FILE_BYTES} bytes"
        )));
    }

    std::fs::create_dir_all(root)
        .map_err(|error| TailscaleIdentityFileError::Io(error.kind().to_string()))?;
    let state_dir = SecureDir::open_child(root, STATE_DIR, true, true)
        .map_err(|error| map_identity_fs_err(Target::StateDir, error))?;
    let state_path = state_dir
        .resolved_path()
        .map_err(|error| map_identity_fs_err(Target::StateDir, error))?;
    let ts_dir = SecureDir::open_child(&state_path, TAILSCALE_DIR, true, true)
        .map_err(|error| map_identity_fs_err(Target::TailscaleDir, error))?;
    let ts_path = ts_dir
        .resolved_path()
        .map_err(|error| map_identity_fs_err(Target::TailscaleDir, error))?;

    let filename = tailscale_identity_filename(name);
    // Refuse replacing an unsafe target (e.g. a symlink or foreign-owned file planted at the path).
    match ts_dir.inspect_file(&filename, false) {
        Ok(_) | Err(SecureFsError::NotFound) => {}
        Err(error) => return Err(map_identity_fs_err(Target::TailscaleIdentity, error)),
    }

    let target = ts_path.join(&filename);
    secure_fs::write_atomic(&target, &encoded, true)
        .map_err(|error| map_identity_fs_err(Target::TailscaleIdentity, error))?;
    ts_dir
        .sync()
        .map_err(|error| map_identity_fs_err(Target::TailscaleDir, error))?;

    // Re-read and parse-verify the persisted file before reporting success.
    let verified = load_tailscale_identity_file(root, name)?.ok_or_else(|| {
        TailscaleIdentityFileError::Io(
            "identity file missing immediately after atomic write".into(),
        )
    })?;
    if verified.updated_at != updated_at {
        return Err(TailscaleIdentityFileError::Corrupt(
            "identity file verification timestamp mismatch".to_owned(),
        ));
    }
    Ok(())
}

/// Checks whether `<root>/state/` holds evidence of prior database state (`honk.db`,
/// `honk.db.corrupt`, or any `honk.db.v*.bak`).
pub fn has_prior_db_evidence(root: &Path) -> Result<PriorDbEvidence, StateError> {
    let directory = match SecureDir::open_child(root, STATE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => return Ok(PriorDbEvidence::default()),
        Err(error) => return Err(map_fs_err(Target::StateDir, error)),
    };
    let has_db_file = directory
        .entry_exists(DB_FILE)
        .map_err(|error| map_fs_err(Target::Database, error))?;
    let has_corrupt_copy = directory
        .entry_exists(CORRUPT_DB_FILE)
        .map_err(|error| map_fs_err(Target::Database, error))?;
    let state_path = directory
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?;
    let mut has_schema_backup = false;
    if let Ok(entries) = std::fs::read_dir(&state_path) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| parse_schema_backup_version(name).is_some())
            {
                has_schema_backup = true;
                break;
            }
        }
    }
    Ok(PriorDbEvidence {
        has_db_file,
        has_corrupt_copy,
        has_schema_backup,
    })
}

/// Attempts read-only recovery of a `tailscale_state` row for `name` from
/// `<root>/state/honk.db.v*.bak` backups, trying the newest schema version first.
///
/// Each backup is opened read-only with the same `SecureDir` identity/permission checks as
/// `inspect_tailscale_state`, verified for `application_id == APPLICATION_ID` and presence of the
/// `tailscale_state` table, and validated by `is_valid_identity` before returning.
pub fn recover_tailscale_identity_from_backups<F>(
    root: &Path,
    name: &str,
    mut is_valid_identity: F,
) -> Result<BackupRecoveryResult, StateError>
where
    F: FnMut(&[u8]) -> bool,
{
    let directory = match SecureDir::open_child(root, STATE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => {
            return Ok(BackupRecoveryResult {
                found_any_backup: false,
                recovered: None,
            });
        }
        Err(error) => return Err(map_fs_err(Target::StateDir, error)),
    };
    let _lock = directory
        .try_lock(LockMode::Shared)
        .map_err(|error| match error {
            SecureFsError::WouldBlock => StateError::Locked,
            other => map_fs_err(Target::StateDir, other),
        })?;
    let state_path = directory
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?;

    let mut candidates: Vec<(i64, String)> = Vec::new();
    let entries = std::fs::read_dir(&state_path).map_err(|_| StateError::Unavailable)?;
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(name_str) = fname.to_str() else {
            continue;
        };
        let Some(version) = parse_schema_backup_version(name_str) else {
            continue;
        };
        candidates.push((version, name_str.to_owned()));
    }
    if candidates.is_empty() {
        return Ok(BackupRecoveryResult {
            found_any_backup: false,
            recovered: None,
        });
    }
    // Newest schema version first, tie-broken deterministically by filename descending.
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));

    for (_, bak_name) in candidates {
        let identity = match directory.inspect_file(&bak_name, false) {
            Ok(id) => id,
            Err(error) => {
                tracing::warn!(
                    backup = %bak_name,
                    %error,
                    "skipping pre-migration backup during Tailscale identity recovery"
                );
                continue;
            }
        };
        let bak_path = state_path.join(&bak_name);
        let connection = match open_checked(&bak_path, identity, OpenFlags::SQLITE_OPEN_READ_ONLY) {
            Ok(conn) => conn,
            Err(error) => {
                tracing::warn!(
                    backup = %bak_name,
                    %error,
                    "could not open pre-migration backup read-only during Tailscale recovery"
                );
                continue;
            }
        };
        if connection.busy_timeout(BUSY_TIMEOUT).map_err(sql).is_err() {
            continue;
        }
        if pragma(&connection, "application_id").ok() != Some(APPLICATION_ID) {
            continue;
        }
        let has_table: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = 'tailscale_state'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if has_table == 0 {
            continue;
        }
        let row: Option<(i64, Vec<u8>)> = connection
            .query_row(
                "SELECT updated_at, record FROM tailscale_state WHERE name = ?1",
                [name],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .unwrap_or(None);
        if let Some((updated_at, record)) = row
            && is_valid_identity(&record)
        {
            return Ok(BackupRecoveryResult {
                found_any_backup: true,
                recovered: Some((bak_name, TailscaleIdentityRecord { updated_at, record })),
            });
        }
    }

    Ok(BackupRecoveryResult {
        found_any_backup: true,
        recovered: None,
    })
}

/// Inspects dedicated `<data_dir>/state/tailscale/*.identity.json` files read-only and extracts
/// public-keys-only summaries. Never exposes private key scalars.
pub(super) fn inspect_tailscale_identity_files(
    data_dir: &Path,
) -> Result<BTreeMap<String, TailscalePublicKeySummary>, StateError> {
    let mut out = BTreeMap::new();
    let state_dir = match SecureDir::open_child(data_dir, STATE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => return Ok(out),
        Err(error) => return Err(map_fs_err(Target::StateDir, error)),
    };
    let state_path = state_dir
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?;
    let ts_dir = match SecureDir::open_child(&state_path, TAILSCALE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => return Ok(out),
        Err(error) => return Err(map_fs_err(Target::TailscaleDir, error)),
    };
    let ts_path = ts_dir
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?;
    let entries = std::fs::read_dir(&ts_path).map_err(|_| StateError::Unavailable)?;
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(fname_str) = fname.to_str() else {
            continue;
        };
        if !fname_str.ends_with(IDENTITY_FILE_SUFFIX) {
            continue;
        }
        let bytes = match read_verified_file(&ts_dir, fname_str) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(TailscaleIdentityFileError::Unsafe(refusal)) => {
                return Err(StateError::Unsafe(refusal));
            }
            Err(TailscaleIdentityFileError::Corrupt(reason)) => {
                tracing::warn!(
                    file = %fname_str,
                    reason = %reason,
                    "ignoring corrupt Tailscale identity file during read-only inspection"
                );
                continue;
            }
            Err(TailscaleIdentityFileError::Io(_)) => return Err(StateError::Unavailable),
        };
        let Ok((name, rec)) = parse_envelope(&bytes, None) else {
            continue;
        };
        // Ignore files whose name hash does not match the filename.
        if tailscale_identity_filename(&name) != fname_str {
            continue;
        }
        let summary = summarize_identity_record(name.clone(), rec.updated_at, &rec.record);
        match out.get(&name) {
            Some(existing) if existing.updated_at >= summary.updated_at => {}
            _ => {
                out.insert(name, summary);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{StateDb, inspect_tailscale_state, save_tailscale_identity_with_timestamp};

    fn sample_identity_json(byte: u8, node_id: Option<u64>) -> Vec<u8> {
        let m_priv = [byte; 32];
        let m_pub = [byte.wrapping_add(1); 32];
        let n_priv = [byte.wrapping_add(2); 32];
        let n_pub = [byte.wrapping_add(3); 32];
        let d_priv = [byte.wrapping_add(4); 32];
        let d_pub = [byte.wrapping_add(5); 32];
        serde_json::to_vec(&serde_json::json!({
            "machine": { "private": m_priv, "public": m_pub },
            "node": { "private": n_priv, "public": n_pub },
            "disco": { "private": d_priv, "public": d_pub },
            "node_id": node_id,
        }))
        .unwrap()
    }

    #[test]
    fn identity_file_roundtrip_and_envelope_format() {
        let dir = tempfile::tempdir().unwrap();
        let raw = sample_identity_json(0x11, Some(42));
        let name = "ts/prod with spaces";

        save_tailscale_identity_file(dir.path(), name, 1_700_000_000, &raw).unwrap();
        let path = tailscale_identity_path(dir.path(), name);
        assert!(path.is_file());
        assert!(
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .ends_with(".identity.json")
        );

        let envelope: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(envelope["version"], 1);
        assert_eq!(envelope["name"], name);
        assert_eq!(envelope["updated_at"], 1_700_000_000);
        assert_eq!(envelope["identity"]["node_id"], 42);

        let loaded = load_tailscale_identity_file(dir.path(), name)
            .unwrap()
            .expect("identity file should load");
        assert_eq!(loaded.updated_at, 1_700_000_000);
        let orig_val: serde_json::Value = serde_json::from_slice(&raw).unwrap();
        let loaded_val: serde_json::Value = serde_json::from_slice(&loaded.record).unwrap();
        assert_eq!(orig_val, loaded_val);
    }

    #[test]
    fn inspect_merges_files_and_legacy_db_with_newer_timestamp_winning() {
        let dir = tempfile::tempdir().unwrap();
        let db = StateDb::open(dir.path()).unwrap();

        let id_file_only = sample_identity_json(0x10, Some(1));
        let id_db_only = sample_identity_json(0x20, Some(2));
        let id_tie_file = sample_identity_json(0x30, Some(30));
        let id_tie_db = sample_identity_json(0x31, Some(31));
        let id_newer_db_file = sample_identity_json(0x40, Some(40));
        let id_newer_db_row = sample_identity_json(0x41, Some(41));

        save_tailscale_identity_file(dir.path(), "alpha-file", 100, &id_file_only).unwrap();
        save_tailscale_identity_with_timestamp(&db, "beta-db", 200, &id_db_only).unwrap();

        save_tailscale_identity_file(dir.path(), "gamma-tie", 300, &id_tie_file).unwrap();
        save_tailscale_identity_with_timestamp(&db, "gamma-tie", 300, &id_tie_db).unwrap();

        save_tailscale_identity_file(dir.path(), "delta-db-newer", 400, &id_newer_db_file).unwrap();
        save_tailscale_identity_with_timestamp(&db, "delta-db-newer", 500, &id_newer_db_row)
            .unwrap();
        drop(db);

        let inspected = inspect_tailscale_state(dir.path()).unwrap();
        let by_name: BTreeMap<_, _> = inspected.into_iter().map(|s| (s.name.clone(), s)).collect();
        assert_eq!(by_name["alpha-file"].node_id, Some(1));
        assert_eq!(by_name["beta-db"].node_id, Some(2));
        // Ties go to the file.
        assert_eq!(by_name["gamma-tie"].node_id, Some(30));
        // Newer updated_at in DB wins.
        assert_eq!(by_name["delta-db-newer"].node_id, Some(41));
        // Output never exposes private key bytes.
        let serialized = serde_json::to_string(&by_name).unwrap();
        assert!(!serialized.contains("private"));
    }

    #[test]
    fn bak_recovery_prefers_newest_schema_version_and_validates_payload() {
        let dir = tempfile::tempdir().unwrap();
        let db = StateDb::open(dir.path()).unwrap();
        let state_dir = dir.path().join(STATE_DIR);
        drop(db);

        let v4_payload = sample_identity_json(0x44, Some(44));
        let v5_payload = sample_identity_json(0x55, Some(55));
        let db_path = state_dir.join(DB_FILE);

        // Create v4 and v5 backups by copying the initialized schema DB.
        let bak_v4 = state_dir.join("honk.db.v4.bak");
        let bak_v5 = state_dir.join("honk.db.v5.bak");
        std::fs::copy(&db_path, &bak_v4).unwrap();
        std::fs::copy(&db_path, &bak_v5).unwrap();
        {
            let c4 = rusqlite::Connection::open(&bak_v4).unwrap();
            c4.execute(
                "INSERT INTO tailscale_state (name, updated_at, record) VALUES (?1, ?2, ?3)",
                rusqlite::params!["ts-main", 400i64, v4_payload],
            )
            .unwrap();
            c4.execute_batch("PRAGMA user_version = 4;").unwrap();
        }
        {
            let c5 = rusqlite::Connection::open(&bak_v5).unwrap();
            c5.execute(
                "INSERT INTO tailscale_state (name, updated_at, record) VALUES (?1, ?2, ?3)",
                rusqlite::params!["ts-main", 500i64, v5_payload.clone()],
            )
            .unwrap();
            c5.execute_batch("PRAGMA user_version = 5;").unwrap();
        }

        let res = recover_tailscale_identity_from_backups(dir.path(), "ts-main", |raw| {
            serde_json::from_slice::<serde_json::Value>(raw)
                .map(|v| v.is_object())
                .unwrap_or(false)
        })
        .unwrap();
        assert!(res.found_any_backup);
        let (bak_name, rec) = res.recovered.expect("should recover from v5 backup");
        assert_eq!(bak_name, "honk.db.v5.bak");
        assert_eq!(rec.updated_at, 500);
        assert_eq!(rec.record, v5_payload);

        // Missing instance returns found_any_backup = true, recovered = None.
        let missing =
            recover_tailscale_identity_from_backups(dir.path(), "ts-other", |_| true).unwrap();
        assert!(missing.found_any_backup);
        assert!(missing.recovered.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn unix_enforces_private_permissions_and_refuses_symlinks() {
        use std::os::unix::fs::{PermissionsExt as _, symlink};

        let dir = tempfile::tempdir().unwrap();
        let raw = sample_identity_json(0x77, Some(7));
        save_tailscale_identity_file(dir.path(), "ts-sec", 100, &raw).unwrap();

        let ts_dir = dir.path().join(STATE_DIR).join(TAILSCALE_DIR);
        let id_path = tailscale_identity_path(dir.path(), "ts-sec");
        assert_eq!(
            std::fs::metadata(&ts_dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(&id_path).unwrap().permissions().mode() & 0o777,
            0o600
        );

        // Loose permissions on identity file must be refused on load and save.
        std::fs::set_permissions(&id_path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(matches!(
            load_tailscale_identity_file(dir.path(), "ts-sec"),
            Err(TailscaleIdentityFileError::Unsafe(_))
        ));
        assert!(matches!(
            save_tailscale_identity_file(dir.path(), "ts-sec", 101, &raw),
            Err(TailscaleIdentityFileError::Unsafe(_))
        ));

        // Symlinked identity file must be refused on load and save.
        std::fs::remove_file(&id_path).unwrap();
        let decoy = dir.path().join("decoy.json");
        std::fs::write(&decoy, b"{}").unwrap();
        symlink(&decoy, &id_path).unwrap();
        assert!(matches!(
            load_tailscale_identity_file(dir.path(), "ts-sec"),
            Err(TailscaleIdentityFileError::Unsafe(Refusal {
                target: Target::TailscaleIdentity,
                rule: crate::state::Rule::Symlink,
            }))
        ));
        assert!(matches!(
            save_tailscale_identity_file(dir.path(), "ts-sec", 102, &raw),
            Err(TailscaleIdentityFileError::Unsafe(Refusal {
                target: Target::TailscaleIdentity,
                rule: crate::state::Rule::Symlink,
            }))
        ));
    }
}
