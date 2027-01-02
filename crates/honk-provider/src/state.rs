//! The state database, `<data_dir>/state/honk.db`: one private SQLite file for
//! everything honk persists.
//!
//! Strict tables hold what the operator cannot regenerate and are written with
//! `synchronous = FULL`; cache tables are written by other connections with
//! `NORMAL`. Both share one `max_page_count` ceiling.

pub mod cache;
pub mod import;
pub mod startup;
pub mod tailscale_identity;
pub use cache::CacheDb;
pub use tailscale_identity::{
    BackupRecoveryResult, PriorDbEvidence, TAILSCALE_DIR, TailscaleIdentityFileError,
    TailscaleIdentityRecord, has_prior_db_evidence, load_tailscale_identity_file,
    recover_tailscale_identity_from_backups, save_tailscale_identity_file,
    tailscale_identity_filename, tailscale_identity_path,
};

use std::path::{Path, PathBuf};

use honk_platform::secure_fs::{
    self, FileIdentity, FileLock, LockMode, RefusalRule, SecureDir, SecureFsError,
};
use parking_lot::{Mutex, MutexGuard};
use rusqlite::{Connection, OpenFlags, OptionalExtension as _, TransactionBehavior};

pub const STATE_DIR: &str = "state";
pub const DB_FILE: &str = "honk.db";
pub const APPLICATION_ID: i64 = 0x686f_6e6b;
pub const SCHEMA_VERSION: i64 = 6;
const PAGE_SIZE: i64 = 4096;
/// 112 MiB of 4 KiB pages.
const MAX_PAGE_COUNT: i64 = 28672;
/// 24 MiB that cache writes leave free: a 16 MiB revision inserted before
/// pruning plus an 8 MiB replaced subscription body.
const STRICT_HEADROOM_PAGES: i64 = 6144;
/// Free pages one `incremental_vacuum` returns to the filesystem (1 MiB), so a
/// tick after a large deletion does not rewrite the whole free list at once.
pub const VACUUM_PAGES: i64 = 256;
const CACHE_KIB: i64 = 256;
const BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(2000);

const SCHEMA: &str = "
CREATE TABLE revision (
  number INTEGER PRIMARY KEY AUTOINCREMENT,
  parent INTEGER REFERENCES revision(number) ON DELETE SET NULL,
  created_at INTEGER NOT NULL, principal TEXT NOT NULL,
  origin TEXT NOT NULL CHECK (origin IN ('import','write','activate')),
  root TEXT NOT NULL,
  sources TEXT NOT NULL,
  content_sha256 TEXT NOT NULL, bytes INTEGER NOT NULL);
CREATE TABLE head (id INTEGER PRIMARY KEY CHECK (id=1), active INTEGER NOT NULL REFERENCES revision(number));
CREATE TABLE listener_secret (api TEXT PRIMARY KEY CHECK (api IN ('native_api','clash_api')), value TEXT NOT NULL);
CREATE TABLE admin (id INTEGER PRIMARY KEY CHECK (id=1), record TEXT NOT NULL CHECK (length(record) <= 4096));
CREATE TABLE subscription_body (key TEXT PRIMARY KEY, fetched_at INTEGER NOT NULL,
  body BLOB NOT NULL CHECK (length(body) <= 8388608));
-- One row per legacy file ever imported, keyed by its configured path: bounded by
-- the paths an operator configures. A row outlives its file so a file an older
-- binary recreates is never imported again.
CREATE TABLE legacy_import (source TEXT PRIMARY KEY, done_at INTEGER NOT NULL);
CREATE TABLE selector (grp TEXT NOT NULL, network TEXT NOT NULL CHECK (network IN ('tcp','udp')),
  member TEXT NOT NULL, PRIMARY KEY (grp, network)) WITHOUT ROWID;
CREATE TABLE delay_sample (node TEXT PRIMARY KEY, delay_ms INTEGER NOT NULL, measured_at INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE dns_answer (key TEXT PRIMARY KEY, expire_at INTEGER NOT NULL,
  entry BLOB NOT NULL CHECK (length(entry) <= 4096));
CREATE INDEX dns_answer_expiry ON dns_answer(expire_at);
CREATE TABLE clash_state (key TEXT PRIMARY KEY CHECK (key IN ('mode','global')), value TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE geodata_settings (id INTEGER PRIMARY KEY CHECK (id=1), record TEXT NOT NULL CHECK (length(record) <= 65536));
CREATE TABLE geodata_status (id INTEGER PRIMARY KEY CHECK (id=1), record TEXT NOT NULL CHECK (length(record) <= 4096));
CREATE TABLE tailscale_state (name TEXT PRIMARY KEY, updated_at INTEGER NOT NULL, record BLOB NOT NULL CHECK (length(record) <= 65536));
CREATE TABLE fakeip_meta (id INTEGER PRIMARY KEY CHECK (id=1), inet4_range TEXT NOT NULL, inet6_range TEXT NOT NULL, inet4_current TEXT NOT NULL, inet6_current TEXT NOT NULL);
CREATE TABLE fakeip_entry (ip TEXT PRIMARY KEY, domain TEXT NOT NULL, is_v6 INTEGER NOT NULL, updated_at INTEGER NOT NULL);
CREATE INDEX fakeip_entry_domain ON fakeip_entry (domain, is_v6);
CREATE TABLE rule_set_cache (tag TEXT PRIMARY KEY, url_hash TEXT NOT NULL, etag TEXT, updated_at INTEGER NOT NULL, body BLOB NOT NULL);
";

/// Upgrades from older versions, in order: entry `n` takes version `n + 1` to
/// `n + 2`. Version 1 files exist both with and without `geodata_settings`,
/// so its upgrade only creates the table when it is missing.
const MIGRATIONS: [&str; 5] = [
    "CREATE TABLE IF NOT EXISTS geodata_settings (id INTEGER PRIMARY KEY CHECK (id=1), record TEXT NOT NULL CHECK (length(record) <= 65536));",
    "CREATE TABLE geodata_status (id INTEGER PRIMARY KEY CHECK (id=1), record TEXT NOT NULL CHECK (length(record) <= 4096));",
    "CREATE TABLE IF NOT EXISTS tailscale_state (name TEXT PRIMARY KEY, updated_at INTEGER NOT NULL, record BLOB NOT NULL CHECK (length(record) <= 65536));",
    "CREATE TABLE IF NOT EXISTS fakeip_meta (id INTEGER PRIMARY KEY CHECK (id=1), inet4_range TEXT NOT NULL, inet6_range TEXT NOT NULL, inet4_current TEXT NOT NULL, inet6_current TEXT NOT NULL);\nCREATE TABLE IF NOT EXISTS fakeip_entry (ip TEXT PRIMARY KEY, domain TEXT NOT NULL, is_v6 INTEGER NOT NULL, updated_at INTEGER NOT NULL);\nCREATE INDEX IF NOT EXISTS fakeip_entry_domain ON fakeip_entry (domain, is_v6);",
    "CREATE TABLE IF NOT EXISTS rule_set_cache (tag TEXT PRIMARY KEY, url_hash TEXT NOT NULL, etag TEXT, updated_at INTEGER NOT NULL, body BLOB NOT NULL);",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StateError {
    #[error("state database is unavailable")]
    Unavailable,
    #[error("state database path is unsafe: {0}")]
    Unsafe(Refusal),
    #[error("state database is corrupt")]
    Corrupt,
    #[error("state database has a foreign application id or a newer schema")]
    Unsupported,
    #[error("state database is locked by `honk-core admin reset`")]
    Locked,
    #[error("another honk-core has the state database open")]
    InUse,
    #[error("failed to back up state database before schema migration")]
    BackupFailed,
}

impl StateError {
    /// Stable cause code for the runtime degradation list.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Unavailable => "unavailable",
            Self::Unsafe(_) => "unsafe",
            Self::Corrupt => "corrupt",
            Self::Unsupported => "unsupported",
            Self::Locked => "locked",
            Self::InUse => "in_use",
            Self::BackupFailed => "backup_failed",
        }
    }
}

/// Which check refused which path. The path is relative to the data directory,
/// so the API can report the rule without the operator's local paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub target: Target,
    pub rule: Rule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    StateDir,
    Database,
    TailscaleDir,
    TailscaleIdentity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    NotOwner,
    GroupOrOtherBits,
    NotDirectory,
    NotFile,
    Symlink,
    /// The file SQLite opened is not the identity that was checked.
    IdentityChanged,
}

impl Target {
    /// Relative to the data directory.
    pub fn relative_path(self) -> &'static str {
        match self {
            Self::StateDir => STATE_DIR,
            Self::Database => "state/honk.db",
            Self::TailscaleDir => "state/tailscale",
            Self::TailscaleIdentity => "state/tailscale/<identity>.identity.json",
        }
    }

    fn directory(self) -> bool {
        matches!(self, Self::StateDir | Self::TailscaleDir)
    }
}

impl Rule {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotOwner => "not_owner",
            Self::GroupOrOtherBits => "group_or_other_bits",
            Self::NotDirectory => "not_directory",
            Self::NotFile => "not_file",
            Self::Symlink => "symlink",
            Self::IdentityChanged => "identity_changed",
        }
    }
}

impl Refusal {
    fn new(target: Target, rule: Rule) -> Self {
        Self { target, rule }
    }

    /// How an operator fixes `path`, the refused path, for the log.
    pub fn fix(&self, path: &Path) -> String {
        let path = path.display();
        #[cfg(unix)]
        match (self.rule, self.target.directory()) {
            (Rule::GroupOrOtherBits, true) => format!("chmod 700 {path}"),
            (Rule::GroupOrOtherBits, false) => format!("chmod 600 {path}"),
            (Rule::NotOwner, _) => format!("chown {} {path}", effective_uid()),
            (Rule::IdentityChanged, _) => format!("stop whatever replaces {path}"),
            (_, true) => format!("replace {path} with a directory"),
            (_, false) => format!("replace {path} with a regular file"),
        }
        #[cfg(not(unix))]
        match (self.rule, self.target.directory()) {
            (Rule::GroupOrOtherBits, _) | (Rule::NotOwner, _) => {
                format!("restrict ACLs on {path} to the current user, SYSTEM, and Administrators")
            }
            (Rule::IdentityChanged, _) => format!("stop whatever replaces {path}"),
            (_, true) => format!("replace {path} with a directory"),
            (_, false) => format!("replace {path} with a regular file"),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.target.relative_path(), self.rule.as_str())
    }
}

impl From<Refusal> for StateError {
    fn from(refusal: Refusal) -> Self {
        Self::Unsafe(refusal)
    }
}

/// Connection class; it decides `synchronous` and `foreign_keys`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Strict,
    Cache,
}

/// The open state database. It holds a shared lock on `state/` for its
/// lifetime (Unix `flock` or Windows sentinel `LockFileEx` on `state/.honk.lock`),
/// so an exclusive lock there means no daemon has the file open.
pub struct StateDb {
    path: PathBuf,
    identity: FileIdentity,
    max_page_count: i64,
    strict: Mutex<Connection>,
    /// `subscription_body` keys of the enabled subscriptions in the published
    /// configuration; `None` until the first publication.
    enabled_subscriptions: Mutex<Option<std::collections::HashSet<String>>>,
    _lock: FileLock,
}

impl StateDb {
    /// Opens or creates `<data_dir>/state/honk.db` and checks its integrity.
    pub fn open(data_dir: &Path) -> Result<Self, StateError> {
        Self::open_with_ceiling(data_dir, MAX_PAGE_COUNT)
    }

    fn open_with_ceiling(data_dir: &Path, max_page_count: i64) -> Result<Self, StateError> {
        let directory = SecureDir::open_child(data_dir, STATE_DIR, true, true)
            .map_err(|error| map_fs_err(Target::StateDir, error))?;
        let lock = directory
            .try_lock(LockMode::Shared)
            .map_err(|error| match error {
                SecureFsError::WouldBlock => StateError::Locked,
                other => map_fs_err(Target::StateDir, other),
            })?;
        let (identity, created) = directory
            .create_or_inspect_file(DB_FILE, true)
            .map_err(|error| map_fs_err(Target::Database, error))?;
        let path = directory
            .resolved_path()
            .map_err(|_| StateError::Unavailable)?
            .join(DB_FILE);
        // Checked read-only first: a read-write connection closing on a file it
        // refuses may checkpoint into it or delete its `-wal`.
        let checked = !created && check_read_only(&path, identity)?;
        let mut connection = open_checked(&path, identity, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        if !checked {
            check(&connection)?;
        }
        create_schema(&directory, &path, &mut connection)?;
        configure(&connection, Class::Strict, max_page_count)?;
        Ok(Self {
            _lock: lock,
            path,
            identity,
            max_page_count,
            strict: Mutex::new(connection),
            enabled_subscriptions: Mutex::new(None),
        })
    }

    pub fn set_enabled_subscriptions(&self, keys: std::collections::HashSet<String>) {
        *self.enabled_subscriptions.lock() = Some(keys);
    }

    /// Pins publication until body cleanup has committed. Acquire after `strict`.
    pub fn enabled_subscriptions(
        &self,
    ) -> MutexGuard<'_, Option<std::collections::HashSet<String>>> {
        self.enabled_subscriptions.lock()
    }

    /// A new connection to the same file, configured for `class`.
    pub fn connect(&self, class: Class) -> Result<Connection, StateError> {
        let connection =
            open_checked(&self.path, self.identity, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        configure(&connection, class, self.max_page_count)?;
        Ok(connection)
    }

    /// Pages cache writes may fill before they prune or skip, so that a strict
    /// write always finds `STRICT_HEADROOM_PAGES` below the ceiling.
    pub fn cache_budget_pages(&self) -> i64 {
        self.max_page_count - STRICT_HEADROOM_PAGES
    }

    #[cfg(any(test, feature = "test_support"))]
    pub fn open_for_test(data_dir: &Path, max_page_count: i64) -> Self {
        Self::open_with_ceiling(data_dir, max_page_count).expect("state db")
    }

    /// The strict connection, `synchronous = FULL`.
    pub fn strict(&self) -> MutexGuard<'_, Connection> {
        self.strict.lock()
    }
}

/// Deletes the administrator record, for `honk-core admin reset`; `Ok(false)`
/// when there was none. Refused while any process has the db open through
/// `StateDb`, because each holds a shared lock on `state/`.
pub fn reset_admin(data_dir: &Path) -> Result<bool, StateError> {
    let directory = SecureDir::open_child(data_dir, STATE_DIR, true, true)
        .map_err(|error| map_fs_err(Target::StateDir, error))?;
    let _lock = directory
        .try_lock(LockMode::Exclusive)
        .map_err(|error| match error {
            SecureFsError::WouldBlock => StateError::InUse,
            other => map_fs_err(Target::StateDir, other),
        })?;
    // Startup takes the shared lock before creating the db.
    if !directory
        .entry_exists(DB_FILE)
        .map_err(|error| map_fs_err(Target::Database, error))?
    {
        return Ok(false);
    }
    let identity = directory
        .inspect_file(DB_FILE, true)
        .map_err(|error| map_fs_err(Target::Database, error))?;
    let path = directory
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?
        .join(DB_FILE);
    let connection = open_checked(&path, identity, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    check(&connection)?;
    // A first start that stopped before creating the schema left no administrator.
    let schema: i64 = connection
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = 'admin'",
            [],
            |row| row.get(0),
        )
        .map_err(sql)?;
    let deleted = if schema == 0 {
        0
    } else {
        connection.execute("DELETE FROM admin", []).map_err(sql)?
    };
    Ok(deleted > 0)
}

/// Which owners of the cache tables are configured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveOwners {
    /// `cache_file.enabled` not false: selectors and delays.
    pub cache: bool,
    /// `cache_file.store_dns`.
    pub dns: bool,
    /// `cache_file.enabled: true`, the native API off and the Clash API on:
    /// Clash mode and GLOBAL.
    pub clash: bool,
    /// `global.store_subscribe`: subscription bodies.
    pub subscriptions: bool,
}

/// Empties the cache tables whose owner is off, so a disabled owner leaves no
/// rows behind. Strict tables are never touched. Call with the instance lock held.
pub fn clear_inactive(state: &StateDb, owners: ActiveOwners) -> Result<(), StateError> {
    let mut tables = Vec::new();
    if !owners.cache {
        tables.extend(["selector", "delay_sample"]);
    }
    if !owners.cache || !owners.dns {
        tables.push("dns_answer");
    }
    if !owners.cache {
        tables.push("clash_state");
    }
    if !owners.subscriptions {
        tables.push("subscription_body");
    }
    let mut connection = state.strict();
    let transaction = connection.transaction().map_err(sql)?;
    for table in tables {
        transaction
            .execute(&format!("DELETE FROM {table}"), [])
            .map_err(sql)?;
    }
    transaction.commit().map_err(sql)
}

/// Loads persisted Tailscale node identity bytes for `name`, or `Ok(None)` if absent.
#[allow(dead_code)]
pub fn load_tailscale_identity(db: &StateDb, name: &str) -> Result<Option<Vec<u8>>, StateError> {
    Ok(load_tailscale_identity_record(db, name)?.map(|rec| rec.record))
}

/// Loads persisted Tailscale node identity bytes and `updated_at` timestamp from `honk.db`.
pub fn load_tailscale_identity_record(
    db: &StateDb,
    name: &str,
) -> Result<Option<TailscaleIdentityRecord>, StateError> {
    db.strict()
        .query_row(
            "SELECT updated_at, record FROM tailscale_state WHERE name = ?1",
            [name],
            |row| {
                Ok(TailscaleIdentityRecord {
                    updated_at: row.get(0)?,
                    record: row.get(1)?,
                })
            },
        )
        .optional()
        .map_err(sql)
}

/// Persists serialized Tailscale node identity bytes for `name` using the strict db connection.
#[allow(dead_code)]
pub fn save_tailscale_identity(db: &StateDb, name: &str, payload: &[u8]) -> Result<(), StateError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    save_tailscale_identity_with_timestamp(db, name, now, payload)
}

/// Persists serialized Tailscale node identity bytes for `name` with an explicit `updated_at`.
pub fn save_tailscale_identity_with_timestamp(
    db: &StateDb,
    name: &str,
    updated_at: i64,
    payload: &[u8],
) -> Result<(), StateError> {
    db.strict()
        .execute(
            "INSERT INTO tailscale_state (name, updated_at, record) VALUES (?1, ?2, ?3)
             ON CONFLICT(name) DO UPDATE SET updated_at = excluded.updated_at, record = excluded.record",
            rusqlite::params![name, updated_at, payload],
        )
        .map(|_| ())
        .map_err(sql)
}

/// Public-key-only metadata extracted from `<data_dir>/state/honk.db` for offline inspection.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TailscalePublicKeySummary {
    pub name: String,
    pub updated_at: i64,
    pub node_id: Option<u64>,
    pub machine_public: Option<String>,
    pub node_public: Option<String>,
    pub disco_public: Option<String>,
}

#[derive(serde::Deserialize)]
struct PersistedPublicKeyPair {
    public: [u8; 32],
}

#[derive(serde::Deserialize)]
struct PersistedPublicIdentity {
    machine: PersistedPublicKeyPair,
    node: PersistedPublicKeyPair,
    disco: PersistedPublicKeyPair,
    #[serde(default)]
    node_id: Option<u64>,
}

fn format_prefixed_hex(prefix: &str, key: &[u8; 32]) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(prefix.len() + 64);
    out.push_str(prefix);
    for byte in key {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

pub(crate) fn summarize_identity_record(
    name: String,
    updated_at: i64,
    record: &[u8],
) -> TailscalePublicKeySummary {
    let parsed = serde_json::from_slice::<PersistedPublicIdentity>(record).ok();
    TailscalePublicKeySummary {
        name,
        updated_at,
        node_id: parsed.as_ref().and_then(|id| id.node_id),
        machine_public: parsed
            .as_ref()
            .map(|id| format_prefixed_hex("mkey:", &id.machine.public)),
        node_public: parsed
            .as_ref()
            .map(|id| format_prefixed_hex("nodekey:", &id.node.public)),
        disco_public: parsed
            .as_ref()
            .map(|id| format_prefixed_hex("discokey:", &id.disco.public)),
    }
}

/// Inspects persisted Tailscale identities read-only without exposing private key scalars,
/// merging dedicated `<data_dir>/state/tailscale/*.identity.json` files with legacy
/// `<data_dir>/state/honk.db` `tailscale_state` rows (newer `updated_at` wins; ties go to file).
/// Returns `Ok(Vec::new())` when no persisted state exists yet.
pub fn inspect_tailscale_state(
    data_dir: &Path,
) -> Result<Vec<TailscalePublicKeySummary>, StateError> {
    let mut merged = tailscale_identity::inspect_tailscale_identity_files(data_dir)?;

    let directory = match SecureDir::open_child(data_dir, STATE_DIR, false, false) {
        Ok(dir) => dir,
        Err(SecureFsError::NotFound) => return Ok(merged.into_values().collect()),
        Err(error) => return Err(map_fs_err(Target::StateDir, error)),
    };
    let _lock = directory
        .try_lock(LockMode::Shared)
        .map_err(|error| match error {
            SecureFsError::WouldBlock => StateError::Locked,
            other => map_fs_err(Target::StateDir, other),
        })?;
    let identity = match directory.inspect_file(DB_FILE, false) {
        Ok(id) => id,
        Err(SecureFsError::NotFound) => return Ok(merged.into_values().collect()),
        Err(error) => return Err(map_fs_err(Target::Database, error)),
    };
    let path = directory
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?
        .join(DB_FILE);
    let read_db = (|| -> Result<Vec<TailscalePublicKeySummary>, StateError> {
        let connection = open_checked(&path, identity, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        connection.busy_timeout(BUSY_TIMEOUT).map_err(sql)?;
        if pragma(&connection, "application_id")? != APPLICATION_ID
            || pragma(&connection, "user_version")? < 4
        {
            return Ok(Vec::new());
        }
        let mut stmt = connection
            .prepare("SELECT name, updated_at, record FROM tailscale_state ORDER BY name")
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |row| {
                let name: String = row.get(0)?;
                let updated_at: i64 = row.get(1)?;
                let record: Vec<u8> = row.get(2)?;
                Ok(summarize_identity_record(name, updated_at, &record))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(sql)?);
        }
        Ok(out)
    })();
    let db_summaries = match read_db {
        Ok(rows) => rows,
        Err(error @ (StateError::Corrupt | StateError::Unsupported)) if !merged.is_empty() => {
            tracing::warn!(
                %error,
                "legacy state database unreadable during Tailscale inspection; using identity files"
            );
            return Ok(merged.into_values().collect());
        }
        Err(error) => return Err(error),
    };
    for summary in db_summaries {
        match merged.get(&summary.name) {
            // Ties go to the dedicated identity file; strictly newer DB timestamp wins.
            Some(existing) if existing.updated_at >= summary.updated_at => {}
            _ => {
                merged.insert(summary.name.clone(), summary);
            }
        }
    }
    Ok(merged.into_values().collect())
}

/// Returns up to `VACUUM_PAGES` free pages to the filesystem. The pragma
/// frees pages as it is stepped, so it is stepped to the end.
pub fn incremental_vacuum(connection: &Connection) -> rusqlite::Result<()> {
    let mut statement =
        connection.prepare(&format!("PRAGMA incremental_vacuum({VACUUM_PAGES})"))?;
    let mut rows = statement.query([])?;
    while rows.next()?.is_some() {}
    Ok(())
}

/// Pages in use: the file's pages minus its free list.
pub fn used_pages(connection: &Connection) -> rusqlite::Result<i64> {
    connection.query_row(
        "SELECT (SELECT page_count FROM pragma_page_count()) - (SELECT freelist_count FROM pragma_freelist_count())",
        [],
        |row| row.get(0),
    )
}

/// Called with the instance lock held, after `open` found a non-strict db
/// corrupt: moves `honk.db` and its `-wal` aside as `honk.db.corrupt` and
/// `honk.db.corrupt-wal`, deletes `-shm` and creates a new file. An earlier
/// `honk.db.corrupt` is never overwritten; honk then runs without a db (`None`).
pub fn reset_corrupt(data_dir: &Path) -> Result<Option<StateDb>, StateError> {
    const CORRUPT: &str = "honk.db.corrupt";
    // Exclusive for the renames: no other process may have the file open.
    let directory = SecureDir::open_child(data_dir, STATE_DIR, false, false)
        .map_err(|error| map_fs_err(Target::StateDir, error))?;
    let lock = directory
        .try_lock(LockMode::Exclusive)
        .map_err(|error| match error {
            SecureFsError::WouldBlock => StateError::InUse,
            other => map_fs_err(Target::StateDir, other),
        })?;
    let shown = directory
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?;
    if directory
        .entry_exists(CORRUPT)
        .map_err(|error| map_fs_err(Target::Database, error))?
    {
        tracing::error!(
            database = %shown.join(DB_FILE).display(),
            earlier = %shown.join(CORRUPT).display(),
            "state database is corrupt and an earlier copy is kept; running without it"
        );
        return Ok(None);
    }
    // The `-wal` moves first: a crash in between must not leave it beside a new file.
    for (from, to) in [("honk.db-wal", "honk.db.corrupt-wal"), (DB_FILE, CORRUPT)] {
        match directory.rename_noreplace(from, to) {
            Ok(()) | Err(SecureFsError::NotFound) => {}
            Err(SecureFsError::AlreadyExists) => {
                tracing::error!(
                    earlier = %shown.join(to).display(),
                    "state database is corrupt and an earlier copy is kept; running without it"
                );
                return Ok(None);
            }
            Err(error) => return Err(map_fs_err(Target::Database, error)),
        }
    }
    directory
        .remove_file("honk.db-shm")
        .map_err(|error| map_fs_err(Target::Database, error))?;
    directory.sync().map_err(|_| StateError::Unavailable)?;
    tracing::warn!(
        kept = %shown.join(CORRUPT).display(),
        "state database was corrupt; moved it aside and started a new one"
    );
    drop(lock);
    drop(directory);
    StateDb::open(data_dir).map(Some)
}

/// A `query_only` connection for readers such as `config export`, whether or
/// not a daemon holds the file open. It sets no pragma that writes and does not
/// checkpoint when it closes; besides the `-shm` index SQLite may create, the
/// only write it can cause is rolling back a rollback journal left by a crash.
/// Only `application_id` and `user_version` are checked, so it can read a file
/// that fails `quick_check`.
#[cfg(feature = "native_api")]
pub fn open_read_only(data_dir: &Path) -> Result<(SecureDir, Connection), StateError> {
    let directory = SecureDir::open_child(data_dir, STATE_DIR, false, false)
        .map_err(|error| map_fs_err(Target::StateDir, error))?;
    let identity = directory
        .inspect_file(DB_FILE, false)
        .map_err(|error| map_fs_err(Target::Database, error))?;
    let path = directory
        .resolved_path()
        .map_err(|_| StateError::Unavailable)?
        .join(DB_FILE);
    // Read-write without CREATE, so a rollback journal left by a crash can be
    // rolled back; `query_only` refuses every other write.
    let connection = open_checked(&path, identity, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    run_pragma(&connection, "PRAGMA query_only = ON")?;
    // Closing as the last connection must not checkpoint and delete the `-wal`.
    connection
        .set_db_config(
            rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,
            true,
        )
        .map_err(sql)?;
    if pragma(&connection, "application_id")? != APPLICATION_ID
        || !(1..=SCHEMA_VERSION).contains(&pragma(&connection, "user_version")?)
    {
        return Err(StateError::Unsupported);
    }
    Ok((directory, connection))
}

fn open_checked(
    path: &Path,
    identity: FileIdentity,
    mode: OpenFlags,
) -> Result<Connection, StateError> {
    let connection = Connection::open_with_flags(
        path,
        mode | OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(sql)?;
    secure_fs::verify_path_identity(path, identity)
        .map_err(|error| map_fs_err(Target::Database, error))?;
    // Before the first read: `quick_check` would otherwise fill the default cache.
    connection.busy_timeout(BUSY_TIMEOUT).map_err(sql)?;
    run_pragma(&connection, &format!("PRAGMA cache_size = -{CACHE_KIB}"))?;
    run_pragma(&connection, "PRAGMA mmap_size = 0")?;
    Ok(connection)
}

/// `Ok(false)` when only a read-write connection can check the file: a
/// rollback journal left by a crash must be rolled back first, which a
/// read-only connection refuses with an `SQLITE_READONLY_*` code.
fn check_read_only(path: &Path, identity: FileIdentity) -> Result<bool, StateError> {
    let hot =
        |error: &rusqlite::Error| error.sqlite_error_code() == Some(rusqlite::ErrorCode::ReadOnly);
    let connection = match Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NOFOLLOW
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        Err(error) if hot(&error) => return Ok(false),
        result => result.map_err(sql)?,
    };
    secure_fs::verify_path_identity(path, identity)
        .map_err(|error| map_fs_err(Target::Database, error))?;
    let quick = (|| -> rusqlite::Result<String> {
        connection.busy_timeout(BUSY_TIMEOUT)?;
        connection.pragma_update(None, "cache_size", -CACHE_KIB)?;
        connection.pragma_update(None, "mmap_size", 0)?;
        connection.query_row("PRAGMA quick_check", [], |row| row.get(0))
    })();
    match quick {
        Err(error) if hot(&error) => Ok(false),
        result => verify(&connection, &result.map_err(sql)?).map(|()| true),
    }
}

fn check(connection: &Connection) -> Result<(), StateError> {
    connection.busy_timeout(BUSY_TIMEOUT).map_err(sql)?;
    let check: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(sql)?;
    verify(connection, &check)
}

fn verify(connection: &Connection, check: &str) -> Result<(), StateError> {
    if check != "ok" {
        return Err(StateError::Corrupt);
    }
    // One snapshot: another process creating the schema between these reads would
    // otherwise look like a foreign file.
    let snapshot = connection.unchecked_transaction().map_err(sql)?;
    let application_id = pragma(&snapshot, "application_id")?;
    let version = pragma(&snapshot, "user_version")?;
    let tables: i64 = snapshot
        .query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get(0))
        .map_err(sql)?;
    match (application_id, version, tables) {
        (0, 0, 0) => Ok(()),
        (APPLICATION_ID, 1..=SCHEMA_VERSION, _) => Ok(()),
        (APPLICATION_ID, 0, _) => Err(StateError::Corrupt),
        _ => Err(StateError::Unsupported),
    }
}

/// Maximum number of pre-migration `honk.db.v<old>.bak` backups retained in `state/`.
const MAX_SCHEMA_BACKUPS: usize = 2;

static BACKUP_TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

struct BackupTempGuard(Option<PathBuf>);

impl BackupTempGuard {
    fn new(path: PathBuf) -> Self {
        Self(Some(path))
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for BackupTempGuard {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = std::fs::remove_file(&path);
            for suffix in ["-journal", "-wal", "-shm"] {
                let mut sidecar = path.as_os_str().to_os_string();
                sidecar.push(suffix);
                let _ = std::fs::remove_file(PathBuf::from(sidecar));
            }
        }
    }
}

/// Parses `<version>` from a pre-migration backup filename `honk.db.v<version>.bak`.
pub(crate) fn parse_schema_backup_version(name: &str) -> Option<i64> {
    let inner = name.strip_prefix("honk.db.v")?.strip_suffix(".bak")?;
    if inner.is_empty() || !inner.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let version = inner.parse::<i64>().ok()?;
    (version > 0).then_some(version)
}

/// Creates a crash-consistent, permission-preserving snapshot of `honk.db` at
/// `<state_dir>/honk.db.v<old_version>.bak` via SQLite's online backup API before
/// an in-place schema upgrade runs. Fails closed with [`StateError::BackupFailed`]
/// if the backup cannot be created or finalized.
fn backup_before_migration(
    directory: &SecureDir,
    db_path: &Path,
    connection: &Connection,
    old_version: i64,
) -> Result<String, StateError> {
    let state_dir = directory
        .resolved_path()
        .map_err(|_| StateError::BackupFailed)?;
    let backup_name = format!("{DB_FILE}.v{old_version}.bak");
    let backup_path = state_dir.join(&backup_name);
    if let Ok(meta) = std::fs::symlink_metadata(&backup_path)
        && (meta.file_type().is_symlink() || meta.is_dir())
    {
        tracing::error!(
            backup = %backup_path.display(),
            "refusing to overwrite non-regular pre-migration backup path"
        );
        return Err(StateError::BackupFailed);
    }

    let seq = BACKUP_TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp_name = format!(
        ".{DB_FILE}.v{old_version}.bak.tmp.{}.{seq}",
        std::process::id()
    );
    let tmp_path = state_dir.join(&tmp_name);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let tmp_file = opts.open(&tmp_path).map_err(|error| {
        tracing::error!(
            path = %tmp_path.display(),
            %error,
            "failed to create pre-migration state database backup staging file"
        );
        StateError::BackupFailed
    })?;
    drop(tmp_file);
    let mut guard = BackupTempGuard::new(tmp_path.clone());

    let backup_result = (|| -> rusqlite::Result<()> {
        let mut dst = Connection::open_with_flags(
            &tmp_path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_NOFOLLOW
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        dst.busy_timeout(BUSY_TIMEOUT)?;
        let backup = rusqlite::backup::Backup::new(connection, &mut dst)?;
        backup.run_to_completion(256, std::time::Duration::from_millis(5), None)?;
        drop(backup);
        let check: String = dst.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
        if check != "ok" {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT),
                Some(format!("pre-migration backup quick_check failed: {check}")),
            ));
        }
        Ok(())
    })();
    if let Err(error) = backup_result {
        tracing::error!(
            source = %db_path.display(),
            backup = %backup_path.display(),
            %error,
            "failed to back up state database before schema migration"
        );
        return Err(StateError::BackupFailed);
    }

    #[cfg(unix)]
    {
        let perms = std::fs::metadata(db_path)
            .map_err(|_| StateError::BackupFailed)?
            .permissions();
        std::fs::set_permissions(&tmp_path, perms).map_err(|_| StateError::BackupFailed)?;
    }
    std::fs::OpenOptions::new()
        .write(true)
        .open(&tmp_path)
        .and_then(|file| file.sync_all())
        .map_err(|error| {
            tracing::error!(
                path = %tmp_path.display(),
                %error,
                "failed to sync pre-migration state database backup"
            );
            StateError::BackupFailed
        })?;
    std::fs::rename(&tmp_path, &backup_path).map_err(|error| {
        tracing::error!(
            from = %tmp_path.display(),
            to = %backup_path.display(),
            %error,
            "failed to finalize pre-migration state database backup"
        );
        StateError::BackupFailed
    })?;
    guard.disarm();
    directory.sync().map_err(|_| StateError::BackupFailed)?;
    tracing::info!(
        backup = %backup_path.display(),
        from_version = old_version,
        to_version = SCHEMA_VERSION,
        "created pre-migration state database backup"
    );
    Ok(backup_name)
}

/// Retains at most [`MAX_SCHEMA_BACKUPS`] `honk.db.v*.bak` backups, always keeping `keep_name`.
fn prune_schema_backups(directory: &SecureDir, keep_name: &str) {
    let Ok(state_dir) = directory.resolved_path() else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(&state_dir) else {
        return;
    };
    let mut others: Vec<(std::time::SystemTime, i64, String)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str == keep_name {
            continue;
        }
        let Some(version) = parse_schema_backup_version(name_str) else {
            continue;
        };
        let Ok(meta) = std::fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_file() {
            continue;
        }
        let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        others.push((modified, version, name_str.to_owned()));
    }
    let keep_others = MAX_SCHEMA_BACKUPS.saturating_sub(1);
    if others.len() <= keep_others {
        return;
    }
    others.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
    });
    let mut removed = false;
    for (_, _, old_name) in others.into_iter().skip(keep_others) {
        if let Err(error) = directory.remove_file(&old_name) {
            tracing::warn!(
                backup = old_name,
                %error,
                "failed to prune old state database migration backup"
            );
        } else {
            removed = true;
        }
    }
    if removed {
        let _ = directory.sync();
    }
}

/// Creation-time pragmas, pre-migration backup, and the schema on an empty or older file.
fn create_schema(
    directory: &SecureDir,
    path: &Path,
    connection: &mut Connection,
) -> Result<(), StateError> {
    let initial_version = pragma(connection, "user_version")?;
    match initial_version {
        SCHEMA_VERSION => return Ok(()),
        0 => connection
            .execute_batch(&format!(
                "PRAGMA page_size = {PAGE_SIZE}; PRAGMA auto_vacuum = INCREMENTAL;"
            ))
            .map_err(sql)?,
        1..SCHEMA_VERSION => {
            if pragma(connection, "application_id")? != APPLICATION_ID {
                return Err(StateError::Unsupported);
            }
        }
        _ => return Err(StateError::Unsupported),
    }

    let created_backup = if (1..SCHEMA_VERSION).contains(&initial_version) {
        Some(backup_before_migration(
            directory,
            path,
            connection,
            initial_version,
        )?)
    } else {
        None
    };

    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Exclusive)
        .map_err(sql)?;
    // A concurrent start may have created or upgraded the schema since the read above.
    let current = pragma(&transaction, "user_version")?;
    let application_id = pragma(&transaction, "application_id")?;
    let schema = match (application_id, current) {
        (APPLICATION_ID, SCHEMA_VERSION) => return Ok(()),
        (0, 0) => SCHEMA.to_owned(),
        (APPLICATION_ID, 1..SCHEMA_VERSION) => {
            if created_backup.is_none() {
                return Err(StateError::BackupFailed);
            }
            MIGRATIONS[current as usize - 1..].concat()
        }
        _ => return Err(StateError::Unsupported),
    };
    transaction
        .execute_batch(&format!(
            "{schema}PRAGMA application_id = {APPLICATION_ID};PRAGMA user_version = {SCHEMA_VERSION};"
        ))
        .map_err(sql)?;
    transaction.commit().map_err(sql)?;

    if let Some(backup_name) = created_backup.as_deref() {
        prune_schema_backups(directory, backup_name);
    }
    Ok(())
}

/// Per-connection pragmas, set on every open.
fn configure(connection: &Connection, class: Class, max_page_count: i64) -> Result<(), StateError> {
    let mode: String = connection
        .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
        .map_err(sql)?;
    let wal = match mode.as_str() {
        "wal" => true,
        // For example, a filesystem without shared memory.
        "delete" => {
            tracing::warn!("state database cannot use WAL; using a rollback journal");
            false
        }
        _ => return Err(StateError::Unavailable),
    };
    for statement in [
        "PRAGMA wal_autocheckpoint = 256".to_owned(),
        "PRAGMA journal_size_limit = 1048576".to_owned(),
        format!("PRAGMA max_page_count = {max_page_count}"),
    ] {
        run_pragma(connection, &statement)?;
    }
    run_pragma(
        connection,
        &format!("PRAGMA synchronous = {}", synchronous(class, wal)),
    )?;
    if class == Class::Strict {
        run_pragma(connection, "PRAGMA foreign_keys = ON")?;
    }
    Ok(())
}

/// `NORMAL` is crash-safe only under WAL; with a rollback journal a cache
/// commit, which can also move strict pages in `incremental_vacuum`, needs `FULL`.
fn synchronous(class: Class, wal: bool) -> &'static str {
    match class {
        Class::Cache if wal => "NORMAL",
        _ => "FULL",
    }
}

fn run_pragma(connection: &Connection, statement: &str) -> Result<(), StateError> {
    connection
        .query_row(statement, [], |_| Ok(()))
        .optional()
        .map(|_| ())
        .map_err(sql)
}

pub fn pragma(connection: &Connection, name: &str) -> Result<i64, StateError> {
    connection
        .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
        .map_err(sql)
}

fn map_fs_err(target: Target, error: SecureFsError) -> StateError {
    match error {
        SecureFsError::Unsafe(rule) => Refusal::new(target, map_rule(rule)).into(),
        _ => StateError::Unavailable,
    }
}

fn map_rule(rule: RefusalRule) -> Rule {
    match rule {
        RefusalRule::NotOwner => Rule::NotOwner,
        RefusalRule::WeakPermissions => Rule::GroupOrOtherBits,
        RefusalRule::NotDirectory => Rule::NotDirectory,
        RefusalRule::NotFile => Rule::NotFile,
        RefusalRule::Symlink => Rule::Symlink,
        RefusalRule::IdentityChanged => Rule::IdentityChanged,
    }
}

#[cfg(unix)]
pub fn effective_uid() -> u32 {
    secure_fs::effective_uid()
}

/// Renames `from` to `to` within `directory`, failing with `EEXIST` rather
/// than replacing `to`. A raw `renameat2` syscall: nix wraps it only for glibc,
/// and releases also target musl.
#[cfg(unix)]
pub fn rename_noreplace<P1, P2>(directory: &std::fs::File, from: &P1, to: &P2) -> nix::Result<()>
where
    P1: ?Sized + nix::NixPath,
    P2: ?Sized + nix::NixPath,
{
    use std::os::fd::AsRawFd as _;

    let fd = directory.as_raw_fd();
    let result = from.with_nix_path(|from| {
        to.with_nix_path(|to| {
            // SAFETY: both paths are NUL-terminated and outlive the call.
            unsafe {
                libc::syscall(
                    libc::SYS_renameat2,
                    fd,
                    from.as_ptr(),
                    fd,
                    to.as_ptr(),
                    libc::RENAME_NOREPLACE,
                )
            }
        })
    })??;
    nix::errno::Errno::result(result).map(drop)
}

pub fn log_sql(error: &rusqlite::Error) {
    let code = error.sqlite_error().map(|error| error.extended_code);
    tracing::debug!(sqlite_code = ?code, "state database operation failed");
}

pub fn sql(error: rusqlite::Error) -> StateError {
    log_sql(&error);
    match error.sqlite_error_code() {
        Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt) => {
            StateError::Corrupt
        }
        Some(rusqlite::ErrorCode::CannotOpen) if is_symlink_refusal(&error) => {
            Refusal::new(Target::Database, Rule::Symlink).into()
        }
        _ => StateError::Unavailable,
    }
}

fn is_symlink_refusal(error: &rusqlite::Error) -> bool {
    error
        .sqlite_error()
        .is_some_and(|error| error.extended_code == rusqlite::ffi::SQLITE_CANTOPEN_SYMLINK)
}

#[cfg(all(unix, test))]
mod tests;

#[cfg(test)]
mod portable_tests {
    use super::*;

    #[test]
    fn a_database_created_meanwhile_is_not_foreign() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(DB_FILE);
        let writer = Connection::open(&path).unwrap();
        writer
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = OFF;")
            .unwrap();
        let reader = Connection::open(&path).unwrap();
        let done = &std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|scope| {
            scope.spawn(move || {
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    writer
                        .execute_batch(&format!(
                            "BEGIN; CREATE TABLE t (x); PRAGMA application_id = {APPLICATION_ID};
                             PRAGMA user_version = {SCHEMA_VERSION}; COMMIT;
                             BEGIN; DROP TABLE t; PRAGMA application_id = 0;
                             PRAGMA user_version = 0; COMMIT;"
                        ))
                        .unwrap();
                }
            });
            let mixed = (0..5000)
                .filter_map(|_| verify(&reader, "ok").err())
                .count();
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            assert_eq!(mixed, 0, "of 5000 checks");
        });
    }

    #[test]
    fn state_db_opens_locks_and_persists_across_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let db = StateDb::open(directory.path()).unwrap();
        assert_eq!(reset_admin(directory.path()), Err(StateError::InUse));
        save_tailscale_identity(&db, "ts-main", br#"{"ok":true}"#).unwrap();
        drop(db);

        let reopened = StateDb::open(directory.path()).unwrap();
        assert_eq!(
            load_tailscale_identity(&reopened, "ts-main").unwrap(),
            Some(br#"{"ok":true}"#.to_vec())
        );
        drop(reopened);
        assert_eq!(reset_admin(directory.path()), Ok(false));
    }

    #[test]
    fn pre_migration_backup_is_portable_crash_consistent_and_prunes_old_backups() {
        let directory = tempfile::tempdir().unwrap();
        drop(StateDb::open(directory.path()).unwrap());
        let state_dir = directory.path().join(STATE_DIR);
        // Fresh open & current-version reopen must not create spurious backups.
        assert!(
            std::fs::read_dir(&state_dir)
                .unwrap()
                .flatten()
                .all(|e| parse_schema_backup_version(&e.file_name().to_string_lossy()).is_none()),
            "fresh install must not create migration backups"
        );
        drop(StateDb::open(directory.path()).unwrap());
        assert!(
            std::fs::read_dir(&state_dir)
                .unwrap()
                .flatten()
                .all(|e| parse_schema_backup_version(&e.file_name().to_string_lossy()).is_none()),
            "already-current db must not create migration backups"
        );

        // Downgrade to v5 with an uncheckpointed WAL row to verify crash-consistent capture.
        let path = state_dir.join(DB_FILE);
        {
            let conn = Connection::open(&path).unwrap();
            conn.set_db_config(
                rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,
                true,
            )
            .unwrap();
            conn.execute_batch(
                "PRAGMA journal_mode = WAL;
                 PRAGMA wal_autocheckpoint = 0;
                 DROP TABLE IF EXISTS rule_set_cache;
                 INSERT INTO tailscale_state (name, updated_at, record) VALUES ('ts-wal', 42, X'CAFEBABE');
                 PRAGMA user_version = 5;",
            )
            .unwrap();
        }
        assert!(
            std::fs::metadata(state_dir.join("honk.db-wal"))
                .map(|m| m.len() > 0)
                .unwrap_or(false),
            "expected uncheckpointed WAL frame before migration"
        );

        // Seed 3 older backups and an unrelated file to verify retention pruning (keep newest 2).
        for (old, content) in [
            ("honk.db.v1.bak", b"v1".as_slice()),
            ("honk.db.v2.bak", b"v2".as_slice()),
            ("honk.db.v3.bak", b"v3".as_slice()),
            ("unrelated.txt", b"keep".as_slice()),
        ] {
            std::fs::write(state_dir.join(old), content).unwrap();
        }

        let migrated = StateDb::open(directory.path()).unwrap();
        assert_eq!(
            pragma(&migrated.strict(), "user_version"),
            Ok(SCHEMA_VERSION)
        );
        drop(migrated);

        // Verify honk.db.v5.bak exists, is self-contained & restorable, and captured WAL data.
        let bak_v5 = state_dir.join("honk.db.v5.bak");
        assert!(
            bak_v5.is_file(),
            "expected honk.db.v5.bak after v5->v6 migration"
        );
        let restore_dir = tempfile::tempdir().unwrap();
        let restored = restore_dir.path().join("restored.db");
        std::fs::copy(&bak_v5, &restored).unwrap();
        let restored_conn = Connection::open(&restored).unwrap();
        assert_eq!(
            restored_conn
                .query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
        assert_eq!(pragma(&restored_conn, "application_id"), Ok(APPLICATION_ID));
        assert_eq!(pragma(&restored_conn, "user_version"), Ok(5));
        let rec: Vec<u8> = restored_conn
            .query_row(
                "SELECT record FROM tailscale_state WHERE name = 'ts-wal'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rec, vec![0xCA, 0xFE, 0xBA, 0xBE]);
        let has_v6_table: i64 = restored_conn
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = 'rule_set_cache'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(has_v6_table, 0);
        drop(restored_conn);

        // Verify retention kept only newest 2 backups (v5 + v3) and left unrelated.txt intact.
        let mut remaining_baks: Vec<String> = std::fs::read_dir(&state_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| parse_schema_backup_version(name).is_some())
            .collect();
        remaining_baks.sort();
        assert_eq!(remaining_baks, vec!["honk.db.v3.bak", "honk.db.v5.bak"]);
        assert!(state_dir.join("unrelated.txt").is_file());

        // Verify backup failure aborts migration and leaves original DB untouched.
        let fail_dir = tempfile::tempdir().unwrap();
        drop(StateDb::open(fail_dir.path()).unwrap());
        let fail_state = fail_dir.path().join(STATE_DIR);
        let fail_db = fail_state.join(DB_FILE);
        {
            let conn = Connection::open(&fail_db).unwrap();
            conn.execute_batch(
                "DROP TABLE IF EXISTS rule_set_cache;
                 INSERT INTO tailscale_state (name, updated_at, record) VALUES ('ts-keep', 7, X'0102');
                 PRAGMA user_version = 5;",
            )
            .unwrap();
        }
        // Block target backup path with a directory (fails closed on every OS including root).
        std::fs::create_dir(fail_state.join("honk.db.v5.bak")).unwrap();
        assert_eq!(
            StateDb::open(fail_dir.path()).err(),
            Some(StateError::BackupFailed)
        );
        // Non-strict startup must also fail closed on BackupFailed.
        let mut cfg = honk_config::Config::default();
        cfg.runtime_mut().store_subscribe = true;
        assert!(
            startup::open_state_db_with_reporter(false, &cfg, fail_dir.path(), None).is_err(),
            "non-strict startup must fail closed when pre-migration backup fails"
        );
        // Original DB remains untouched at v5 with its rows intact and no leftover temp files.
        let untouched = Connection::open(&fail_db).unwrap();
        assert_eq!(pragma(&untouched, "user_version"), Ok(5));
        let keep: Vec<u8> = untouched
            .query_row(
                "SELECT record FROM tailscale_state WHERE name = 'ts-keep'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(keep, vec![0x01, 0x02]);
        assert!(
            std::fs::read_dir(&fail_state)
                .unwrap()
                .flatten()
                .all(|e| !e.file_name().to_string_lossy().contains(".bak.tmp.")),
            "staging backup file must be cleaned up on failure"
        );
    }
}
