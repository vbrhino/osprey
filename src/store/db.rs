//! Opening the store file and keeping its schema up to date.

use std::cmp::Ordering;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use directories::ProjectDirs;
use rusqlite::{Connection, TransactionBehavior};

/// What can go wrong opening or keeping the local store.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// SQLite refused a statement or a pragma.
    #[error("store: {0}")]
    Sql(#[from] rusqlite::Error),
    /// The file, its directory or its schema version could not be dealt with.
    #[error("store: {0}")]
    Io(#[from] io::Error),
    /// This system gave us no data directory to keep the store in.
    #[error("store: no data directory on this system")]
    NoDataDir,
}

/// How long a write waits for another connection to release the file.
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);

/// The schema, one script per version; `PRAGMA user_version` counts the scripts already run.
const MIGRATIONS: &[&str] = &[
    r#"
CREATE TABLE profiles (
    id          INTEGER PRIMARY KEY,
    folder      TEXT    NOT NULL,
    name        TEXT    NOT NULL,
    environment TEXT    NOT NULL,
    host        TEXT    NOT NULL,
    port        INTEGER NOT NULL,
    "database"  TEXT,
    "user"      TEXT    NOT NULL,
    trust_cert  INTEGER NOT NULL,
    encrypt     INTEGER NOT NULL,
    read_only   INTEGER NOT NULL
);

CREATE TABLE history (
    id          INTEGER PRIMARY KEY,
    server_name TEXT    NOT NULL,
    "database"  TEXT    NOT NULL,
    sql         TEXT    NOT NULL,
    first_run   INTEGER NOT NULL,
    last_run    INTEGER NOT NULL,
    run_count   INTEGER NOT NULL,
    favorite    INTEGER NOT NULL,
    UNIQUE (server_name, "database", sql)
);

CREATE INDEX history_by_database ON history (server_name, "database", last_run);

CREATE TABLE favorite_tables (
    server_name TEXT    NOT NULL,
    "database"  TEXT    NOT NULL,
    "schema"    TEXT    NOT NULL,
    name        TEXT    NOT NULL,
    PRIMARY KEY (server_name, "database", "schema", name)
);
"#,
    r#"
CREATE TABLE db_settings (
    server_name    TEXT    NOT NULL,
    "database"     TEXT    NOT NULL,
    confirm_writes INTEGER NOT NULL,
    PRIMARY KEY (server_name, "database")
);

CREATE TABLE ai_providers (
    id         INTEGER PRIMARY KEY,
    name       TEXT    NOT NULL,
    program    TEXT    NOT NULL,
    args       TEXT    NOT NULL,
    local      INTEGER NOT NULL,
    is_default INTEGER NOT NULL
);

CREATE TABLE tabs (
    position INTEGER PRIMARY KEY,
    title    TEXT    NOT NULL,
    sql      TEXT    NOT NULL
);

ALTER TABLE profiles ADD COLUMN ai_local_only INTEGER NOT NULL DEFAULT 0;
"#,
    r#"
ALTER TABLE profiles ADD COLUMN kind TEXT NOT NULL DEFAULT 'mssql';
ALTER TABLE profiles ADD COLUMN color TEXT;
ALTER TABLE tabs ADD COLUMN profile_id INTEGER;
"#,
    // AUTOINCREMENT: a deleted profile's id is never handed out again, so no new profile can
    // inherit the keychain entry `profile-<id>` of an old one.
    r#"
CREATE TABLE profiles_next (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    folder        TEXT    NOT NULL,
    name          TEXT    NOT NULL,
    environment   TEXT    NOT NULL,
    host          TEXT    NOT NULL,
    port          INTEGER NOT NULL,
    "database"    TEXT,
    "user"        TEXT    NOT NULL,
    trust_cert    INTEGER NOT NULL,
    encrypt       INTEGER NOT NULL,
    read_only     INTEGER NOT NULL,
    ai_local_only INTEGER NOT NULL DEFAULT 0,
    kind          TEXT    NOT NULL DEFAULT 'mssql',
    color         TEXT
);

INSERT INTO profiles_next
    (id, folder, name, environment, host, port, "database", "user", trust_cert, encrypt,
     read_only, ai_local_only, kind, color)
SELECT id, folder, name, environment, host, port, "database", "user", trust_cert, encrypt,
       read_only, ai_local_only, kind, color
FROM profiles;

DROP TABLE profiles;
ALTER TABLE profiles_next RENAME TO profiles;
"#,
    r#"
CREATE TABLE db_settings_next (
    profile_id     INTEGER NOT NULL,
    "database"     TEXT    NOT NULL,
    confirm_writes INTEGER NOT NULL,
    PRIMARY KEY (profile_id, "database")
);

INSERT INTO db_settings_next (profile_id, "database", confirm_writes)
SELECT 0, "database", confirm_writes FROM db_settings WHERE server_name = '';

DROP TABLE db_settings;
ALTER TABLE db_settings_next RENAME TO db_settings;
"#,
    r#"
ALTER TABLE ai_providers ADD COLUMN share_server INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_providers ADD COLUMN share_error INTEGER NOT NULL DEFAULT 0;
UPDATE ai_providers SET share_server = local, share_error = local;

CREATE TABLE app_settings (
    name  TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
"#,
    r#"
ALTER TABLE profiles ADD COLUMN auth TEXT NOT NULL DEFAULT 'password';
"#,
    r#"
CREATE TABLE schema_marks (
    server_name TEXT    NOT NULL,
    "database"  TEXT    NOT NULL,
    "schema"    TEXT    NOT NULL,
    mark        TEXT    NOT NULL CHECK (mark IN ('favorite', 'hidden')),
    PRIMARY KEY (server_name, "database", "schema")
);
"#,
    r#"
CREATE TABLE recent_objects (
    server_name TEXT    NOT NULL,
    "database"  TEXT    NOT NULL,
    "schema"    TEXT    NOT NULL,
    name        TEXT    NOT NULL,
    last_used   INTEGER NOT NULL,
    uses        INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (server_name, "database", "schema", name)
);
"#,
    r#"
ALTER TABLE profiles ADD COLUMN tenant TEXT;
ALTER TABLE profiles ADD COLUMN "namespace" TEXT;
ALTER TABLE profiles ADD COLUMN issuer_url TEXT;
ALTER TABLE profiles ADD COLUMN audience TEXT;
"#,
    r#"
CREATE TABLE index_views (
    server_name TEXT    NOT NULL,
    index_name  TEXT    NOT NULL,
    view_json   TEXT    NOT NULL,
    updated_at  INTEGER NOT NULL,
    PRIMARY KEY (server_name, index_name)
);
"#,
];

/// The file name of the store inside the data dir.
const STORE_FILE: &str = "store.sqlite3";

/// The local SQLite file holding profiles, query history and favorite tables.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens the store at `<data dir>/osprey/store.sqlite3`, creating the directory; a data dir of
    /// the former app name is moved there first.
    pub fn open_default() -> Result<Self, StoreError> {
        let dirs = project_dirs();
        let legacy = ProjectDirs::from("", "", LEGACY_APP);
        if let (Some(dirs), Some(legacy)) = (&dirs, &legacy)
            && let Err(error) = move_legacy_data(legacy.data_dir(), dirs.data_dir())
        {
            eprintln!("{error}");
            return Err(error.into());
        }
        Self::open(&default_path(dirs)?)
    }

    /// Opens the store file at `path`, creating it and any missing parent directory.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let mut store = Self {
            conn: Connection::open(path)?,
        };
        // WAL belongs to the file, so it is set only where there is a file.
        store.conn().pragma_update(None, "journal_mode", "WAL")?;
        configure(&mut store.conn)?;
        Ok(store)
    }

    /// Opens a store that lives only in memory, for tests and throwaway runs.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let mut store = Self {
            conn: Connection::open_in_memory()?,
        };
        configure(&mut store.conn)?;
        Ok(store)
    }

    /// The connection the sibling store modules run their queries on.
    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }

    /// The directory of the store file; None for a store in memory.
    pub(crate) fn dir(&self) -> Option<PathBuf> {
        let file = self.conn.path().filter(|path| !path.is_empty())?;
        Path::new(file).parent().map(Path::to_path_buf)
    }
}

/// The app name of the product's former name; its data dir is moved to the current one once.
const LEGACY_APP: &str = "mssql-ui";

/// Moves everything in the `legacy` data dir into `current`, unless `current` already holds a store.
/// A move that fails names both dirs and leaves what has not moved in `legacy`.
fn move_legacy_data(legacy: &Path, current: &Path) -> io::Result<()> {
    if current.join(STORE_FILE).exists() || !legacy.is_dir() {
        return Ok(());
    }
    let failed = |action: &str, error: io::Error| {
        io::Error::other(format!(
            "moving the data of {} to {}: {action}: {error}; what has not moved stays in {}",
            legacy.display(),
            current.display(),
            legacy.display()
        ))
    };
    std::fs::create_dir_all(current).map_err(|error| failed("creating the new dir", error))?;
    for entry in std::fs::read_dir(legacy).map_err(|error| failed("listing the old dir", error))? {
        let entry = entry.map_err(|error| failed("listing the old dir", error))?;
        let name = entry.file_name();
        std::fs::rename(entry.path(), current.join(&name))
            .map_err(|error| failed(&format!("moving {}", name.to_string_lossy()), error))?;
    }
    std::fs::remove_dir(legacy).map_err(|error| failed("removing the emptied old dir", error))
}

/// Where this build keeps its store, or None when the system has no data directory for it.
fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", "osprey")
}

/// The file the store lives in, or why this system has nowhere to keep one.
fn default_path(dirs: Option<ProjectDirs>) -> Result<PathBuf, StoreError> {
    let dirs = dirs.ok_or(StoreError::NoDataDir)?;
    Ok(dirs.data_dir().join(STORE_FILE))
}

/// The settings every connection needs however it was opened, then the migrations it is behind on.
fn configure(conn: &mut Connection) -> Result<(), StoreError> {
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(conn)
}

/// Runs every migration the store has not seen yet in one transaction, then records the version.
fn migrate(conn: &mut Connection) -> Result<(), StoreError> {
    if stopped_at(conn)?.is_none() {
        return Ok(());
    }
    // IMMEDIATE takes the write lock before migrating: a second process opening the same new file
    // waits for the first, then reads the version it wrote instead of running migration 1 again.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(done) = stopped_at(&tx)? {
        for script in &MIGRATIONS[done..] {
            tx.execute_batch(script)?;
        }
        tx.pragma_update(None, "user_version", MIGRATIONS.len() as u32)?;
    }
    tx.commit()?;
    Ok(())
}

/// The index of the first script still to run, None when the store is already current.
fn stopped_at(conn: &Connection) -> Result<Option<usize>, StoreError> {
    let done = conn.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))? as usize;
    match done.cmp(&MIGRATIONS.len()) {
        Ordering::Greater => Err(StoreError::Io(io::Error::other(format!(
            "written by a newer osprey: schema {done}, this build knows {}",
            MIGRATIONS.len()
        )))),
        Ordering::Equal => Ok(None),
        Ordering::Less => Ok(Some(done)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conn::config::DbKey;
    use crate::es::index_query::IndexView;
    use crate::store::favorites::{SchemaMark, TableRef};
    use crate::store::profiles::{Auth, Kind};
    use crate::store::tabs::SavedTab;
    use std::collections::BTreeMap;
    use std::ffi::OsStr;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU32;

    /// A path in the temp dir, unique per test, with everything under it removed on drop.
    struct TempPath(PathBuf);

    impl TempPath {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(1);
            let path = std::env::temp_dir().join(format!(
                "osprey-store-{}-{tag}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            let this = Self(path);
            this.clean();
            this
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn clean(&self) {
            for suffix in ["", "-wal", "-shm"] {
                let mut path = self.0.clone().into_os_string();
                path.push(suffix);
                let _ = std::fs::remove_file(Path::new(&path));
            }
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Drop for TempPath {
        fn drop(&mut self) {
            self.clean();
        }
    }

    fn names(conn: &Connection, sql: &str) -> Vec<String> {
        let mut stmt = conn.prepare(sql).expect("query");
        stmt.query_map([], |row| row.get(0))
            .expect("rows")
            .collect::<Result<_, _>>()
            .expect("names")
    }

    // A wrong app or file name opens an empty store elsewhere: every saved profile seems lost.
    #[test]
    fn the_default_store_path_is_the_app_data_dir_and_no_data_dir_is_no_data_dir() {
        let dirs = project_dirs().expect("a data dir for the app");
        let path = default_path(project_dirs()).expect("default store path");

        // The store sits in the app's own data dir, and that dir carries the app name. Where the
        // name sits is the platform's choice: macOS and Linux end the data dir at `osprey`,
        // Windows keeps a `data` dir under it.
        assert_eq!(path.parent(), Some(dirs.data_dir()), "{path:?}");
        assert!(
            dirs.data_dir()
                .components()
                .any(|part| part.as_os_str() == "osprey"),
            "the app name is in the path: {:?}",
            dirs.data_dir()
        );
        assert_eq!(
            path.file_name().and_then(OsStr::to_str),
            Some("store.sqlite3")
        );

        let error = default_path(None).expect_err("nowhere to keep a store");
        assert!(matches!(error, StoreError::NoDataDir), "{error}");
    }

    // A rename that only moves store.sqlite3 loses the WAL (unflushed rows) and the user's scripts.
    #[test]
    fn a_legacy_data_dir_moves_whole_into_a_missing_current_dir() {
        let root = TempPath::new("legacy-move");
        let (legacy, current) = (root.path().join("old"), root.path().join("new"));
        std::fs::create_dir_all(legacy.join("diagnostics")).expect("legacy dirs");
        for file in ["store.sqlite3", "store.sqlite3-wal", "diagnostics/x"] {
            std::fs::write(legacy.join(file), file).expect("legacy file");
        }

        move_legacy_data(&legacy, &current).expect("move");

        for file in ["store.sqlite3", "store.sqlite3-wal", "diagnostics/x"] {
            let moved = std::fs::read_to_string(current.join(file)).expect("moved file");
            assert_eq!(moved, file);
        }
        assert!(!legacy.exists(), "the emptied legacy dir is gone");
    }

    // Moving over a store the user already works in would replace their current profiles with old ones.
    #[test]
    fn a_current_store_leaves_the_legacy_data_dir_untouched() {
        let root = TempPath::new("legacy-keep");
        let (legacy, current) = (root.path().join("old"), root.path().join("new"));
        std::fs::create_dir_all(&legacy).expect("legacy dir");
        std::fs::create_dir_all(&current).expect("current dir");
        std::fs::write(legacy.join("store.sqlite3"), "old").expect("legacy store");
        std::fs::write(current.join("store.sqlite3"), "new").expect("current store");

        move_legacy_data(&legacy, &current).expect("no-op");

        assert_eq!(
            std::fs::read_to_string(legacy.join("store.sqlite3")).expect("old"),
            "old"
        );
        assert_eq!(
            std::fs::read_to_string(current.join("store.sqlite3")).expect("new"),
            "new"
        );
    }

    // A first run has no legacy dir: it must not fail or create the new dir behind the store's back.
    // A typo in the legacy name silently disables the migration for every existing user.
    #[test]
    fn no_legacy_data_dir_is_no_move_and_the_legacy_name_is_the_old_app_name() {
        let root = TempPath::new("legacy-absent");

        move_legacy_data(&root.path().join("old"), &root.path().join("new")).expect("no-op");

        assert!(!root.path().join("new").exists());
        assert_eq!(LEGACY_APP, "mssql-ui");
    }

    // A swallowed move error would open an empty store while the real one sits in the old dir.
    #[test]
    fn a_failed_move_names_both_dirs_and_keeps_what_has_not_moved() {
        let root = TempPath::new("legacy-fail");
        let (legacy, current) = (root.path().join("old"), root.path().join("new"));
        std::fs::create_dir_all(legacy.join("diagnostics")).expect("legacy dirs");
        std::fs::write(legacy.join("diagnostics/x"), "x").expect("legacy file");
        std::fs::create_dir_all(current.join("diagnostics")).expect("current dirs");
        std::fs::write(current.join("diagnostics/y"), "y").expect("current file");

        let error = move_legacy_data(&legacy, &current).expect_err("collision");

        let text = error.to_string();
        assert!(text.contains(&legacy.display().to_string()), "{text}");
        assert!(text.contains(&current.display().to_string()), "{text}");
        assert!(legacy.join("diagnostics/x").exists());
    }

    // Pragmas are per connection: without them a second writer hits SQLITE_BUSY and a crash loses rows.
    #[test]
    fn opening_a_file_store_sets_wal_foreign_keys_and_the_busy_timeout() {
        let file = TempPath::new("pragmas");

        let store = Store::open(file.path()).expect("open");

        let journal: String = store
            .conn()
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .expect("journal_mode");
        assert_eq!(journal, "wal");
        let foreign_keys: i64 = store
            .conn()
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .expect("foreign_keys");
        assert_eq!(foreign_keys, 1);
        let busy_timeout: i64 = store
            .conn()
            .pragma_query_value(None, "busy_timeout", |row| row.get(0))
            .expect("busy_timeout");
        assert_eq!(busy_timeout, 2_000);
    }

    // Without user_version the next open runs migration 1 again and dies on CREATE TABLE.
    #[test]
    fn the_migrations_create_every_table_and_record_version_eleven() {
        let store = Store::open_in_memory().expect("in memory");

        assert_eq!(
            names(
                store.conn(),
                "SELECT name FROM sqlite_master \
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name"
            ),
            [
                "ai_providers",
                "app_settings",
                "db_settings",
                "favorite_tables",
                "history",
                "index_views",
                "profiles",
                "recent_objects",
                "schema_marks",
                "tabs",
            ]
        );
        assert_eq!(
            names(
                store.conn(),
                "SELECT name FROM sqlite_master \
                 WHERE type = 'index' AND sql IS NOT NULL ORDER BY name"
            ),
            ["history_by_database"]
        );
        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11);
    }

    // A migration that only runs on a fresh file, or a NOT NULL column without a default,
    // leaves an existing store stuck at its old version or its profiles unreadable.
    #[test]
    fn a_version_one_file_with_a_profile_migrates_to_five_and_keeps_the_profile() {
        let file = TempPath::new("v1");
        {
            // A store as an older build left it: migration 1 only, version recorded as 1.
            let other = Connection::open(file.path()).expect("older build opens");
            other.execute_batch(MIGRATIONS[0]).expect("older migration");
            other
                .pragma_update(None, "user_version", 1u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"database\", \"user\", \
                      trust_cert, encrypt, read_only) \
                     VALUES ('', 'local', 'local', 'example.test', 1433, 'master', 'sa', 0, 1, 1)",
                    [],
                )
                .expect("profile of the older build");
        }

        let store = Store::open(file.path()).expect("open a version one store");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11);
        assert_eq!(
            names(
                store.conn(),
                "SELECT name || '=' || ai_local_only FROM profiles"
            ),
            ["local=0"],
            "the profile survives and the new flag starts at 0"
        );
    }

    // Dropping the backfill makes an upgraded local provider silently stop getting the server name
    // and the error text it always had.
    #[test]
    fn upgrading_keeps_sharing_for_local_providers_only() {
        let file = TempPath::new("v5");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..5] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 5u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO ai_providers (name, program, args, local, is_default) \
                     VALUES ('here', 'qwen', '[]', 1, 0), ('cloud', 'claude', '[]', 0, 0)",
                    [],
                )
                .expect("providers of the older build");
        }

        let store = Store::open(file.path()).expect("open a version five store");

        assert_eq!(
            names(
                store.conn(),
                "SELECT name || '=' || share_server || share_error FROM ai_providers ORDER BY name"
            ),
            ["cloud=00", "here=11"]
        );
    }

    // A default other than 'password', or a column the old rows cannot get, would turn every saved
    // profile into one that skips its keychain password.
    #[test]
    fn a_version_six_file_keeps_its_profiles_on_password_auth() {
        let file = TempPath::new("v6");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..6] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 6u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"database\", \"user\", \
                      trust_cert, encrypt, read_only) \
                     VALUES ('', 'local', 'local', 'example.test', 1433, 'master', 'sa', 0, 1, 1)",
                    [],
                )
                .expect("profile of the older build");
        }

        let store = Store::open(file.path()).expect("open a version six store");

        let profiles = store.profiles().expect("profiles");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].cfg.auth, Auth::Password);
    }

    // A column added only to the fresh-file script, or a NOT NULL kind the older rows cannot get,
    // leaves a version two store unopenable or its profile and tab gone on the next start.
    #[test]
    fn a_version_two_file_with_a_profile_and_a_tab_migrates_to_five_and_keeps_both() {
        let file = TempPath::new("v2");
        {
            // A store as the build before this one left it: migrations 1 and 2, version 2.
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..2] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 2u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"database\", \"user\", \
                      trust_cert, encrypt, read_only, ai_local_only) \
                     VALUES ('', 'local', 'local', 'example.test', 1433, 'master', 'sa', 0, 1, 1, 0)",
                    [],
                )
                .expect("profile of the older build");
            other
                .execute(
                    "INSERT INTO tabs (position, title, sql) VALUES (0, 'Query 1', 'SELECT 1')",
                    [],
                )
                .expect("tab of the older build");
        }

        let store = Store::open(file.path()).expect("open a version two store");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11);
        let profiles = store.profiles().expect("profiles of the older build");
        assert_eq!(
            profiles
                .iter()
                .map(|profile| (profile.name.as_str(), profile.kind, profile.color))
                .collect::<Vec<_>>(),
            [("local", Kind::Mssql, None)],
            "the profile survives with the kind and colour it never had"
        );
        assert_eq!(
            store.tabs().expect("tabs of the older build"),
            [SavedTab {
                title: "Query 1".into(),
                sql: "SELECT 1".into(),
                profile_id: None,
            }],
            "the tab survives unbound"
        );
    }

    // A marks table only in the fresh-file script, or a migration that runs before the older rows
    // are there, leaves a version seven store without the table or without what it already held.
    #[test]
    fn a_version_seven_file_gets_its_marks_table_and_keeps_its_rows() {
        let file = TempPath::new("v7");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..7] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 7u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO favorite_tables (server_name, \"database\", \"schema\", name) \
                     VALUES ('example.test', 'Sales', 'sales', 'Orders')",
                    [],
                )
                .expect("star of the older build");
        }

        let store = Store::open(file.path()).expect("open a version seven store");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11, "the store is on the newest schema");
        assert_eq!(
            store.favorite_tables("example.test").expect("stars"),
            BTreeMap::from([(
                "Sales".to_owned(),
                vec![TableRef {
                    schema: "sales".to_owned(),
                    name: "Orders".to_owned(),
                }],
            )]),
            "the star the older build wrote survives"
        );
        assert_eq!(
            store.schema_marks("example.test").expect("marks"),
            BTreeMap::new(),
            "the new table is there to read"
        );
    }

    // A migration that renumbers the schema or writes its script into the wrong slot leaves a
    // version eight store without a recent list, or without what it already held.
    #[test]
    fn a_version_eight_file_gets_its_recent_table_and_keeps_its_rows() {
        let file = TempPath::new("v8");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..8] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 8u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO favorite_tables (server_name, \"database\", \"schema\", name) \
                     VALUES ('example.test', 'Sales', 'sales', 'Orders')",
                    [],
                )
                .expect("star of the older build");
            other
                .execute(
                    "INSERT INTO schema_marks VALUES ('example.test', 'Sales', 'audit', 'hidden')",
                    [],
                )
                .expect("mark of the older build");
        }

        let store = Store::open(file.path()).expect("open a version eight store");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11, "the store is on the newest schema");
        assert_eq!(
            store.favorite_tables("example.test").expect("stars"),
            BTreeMap::from([(
                "Sales".to_owned(),
                vec![TableRef {
                    schema: "sales".to_owned(),
                    name: "Orders".to_owned(),
                }],
            )]),
            "the star the older build wrote survives"
        );
        assert_eq!(
            store.schema_marks("example.test").expect("marks"),
            BTreeMap::from([(
                "Sales".to_owned(),
                BTreeMap::from([("audit".to_owned(), SchemaMark::Hidden)])
            )]),
            "the mark the older build wrote survives"
        );
        store
            .touch_object(
                &DbKey {
                    server_name: "example.test".to_owned(),
                    database: "Sales".to_owned(),
                },
                "sales",
                "Orders",
            )
            .expect("the new table takes a write");
        assert_eq!(
            store
                .recent_objects("example.test", 10)
                .expect("recents")
                .values()
                .flatten()
                .map(|object| object.name.as_str())
                .collect::<Vec<_>>(),
            ["Orders"],
            "and the new list reads back what was just written"
        );
    }

    // Keyed on less than (server, database, sql), the same query on a second database fails to record.
    #[test]
    fn history_holds_one_entry_per_server_database_and_sql() {
        let store = Store::open_in_memory().expect("in memory");
        let run = |server: &str, database: &str, sql: &str| {
            store.conn().execute(
                "INSERT INTO history \
                 (server_name, \"database\", sql, first_run, last_run, run_count, favorite) \
                 VALUES (?, ?, ?, 1, 1, 1, 0)",
                [server, database, sql],
            )
        };

        assert!(run("example.test", "master", "SELECT 1").is_ok());
        assert!(run("example.test", "model", "SELECT 1").is_ok());
        assert!(run("other.example.test", "master", "SELECT 1").is_ok());
        let duplicate = run("example.test", "master", "SELECT 1")
            .expect_err("the same sql in one database is one entry");
        assert!(
            duplicate.to_string().contains("UNIQUE constraint failed"),
            "{duplicate}"
        );

        assert_eq!(
            names(
                store.conn(),
                "SELECT group_concat(name, ',') FROM pragma_index_info('history_by_database')"
            ),
            ["server_name,database,last_run"]
        );
    }

    // Keyed on less than all four columns, the same table name in another schema cannot be starred.
    #[test]
    fn favorite_tables_keys_a_table_by_server_database_schema_and_name() {
        let store = Store::open_in_memory().expect("in memory");
        let star = |database: &str, schema: &str, name: &str| {
            store.conn().execute(
                "INSERT INTO favorite_tables (server_name, \"database\", \"schema\", name) \
                 VALUES ('example.test', ?, ?, ?)",
                [database, schema, name],
            )
        };

        assert!(star("master", "dbo", "Orders").is_ok());
        assert!(star("master", "sales", "Orders").is_ok());
        assert!(star("model", "dbo", "Orders").is_ok());
        let duplicate = star("master", "dbo", "Orders").expect_err("one row per table");
        assert!(
            duplicate.to_string().contains("UNIQUE constraint failed"),
            "{duplicate}"
        );
    }

    // A reopen that re-ran migration 1 dies on CREATE TABLE; one on another file loses the rows.
    #[test]
    fn reopening_the_same_file_keeps_its_rows_and_skips_finished_migrations() {
        let file = TempPath::new("reopen");
        {
            let store = Store::open(file.path()).expect("open");
            let insert = |database: Option<&str>| {
                store.conn().execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"database\", \"user\", \
                      trust_cert, encrypt, read_only) \
                     VALUES ('', 'local', 'local', 'example.test', 1433, ?, 'sa', 0, 1, 1)",
                    [database],
                )
            };
            insert(Some("master")).expect("profile with a database");
            insert(None).expect("profile without a database");
        }

        let store = Store::open(file.path()).expect("reopen");

        assert_eq!(
            names(
                store.conn(),
                "SELECT coalesce(\"database\", '-') FROM profiles ORDER BY rowid"
            ),
            ["master", "-"]
        );
    }

    // A newer store holds tables this build does not know; opening it rewrites the file in the old shape.
    #[test]
    fn a_store_written_by_a_newer_build_is_refused() {
        let file = TempPath::new("newer");
        {
            let store = Store::open(file.path()).expect("open");
            store
                .conn()
                .pragma_update(None, "user_version", 99)
                .expect("version");
        }

        let Err(error) = Store::open(file.path()) else {
            panic!("a store from a newer build was opened");
        };

        assert_eq!(
            error.to_string(),
            "store: written by a newer osprey: schema 99, this build knows 11"
        );
    }

    // SQLite creates the file but not the directory: a first run would start without a store.
    #[test]
    fn open_creates_a_missing_parent_directory() {
        let base = TempPath::new("nested");
        let path = base.path().join("deeper/store.sqlite3");

        let store = Store::open(&path).expect("open into a missing directory");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11);
    }

    // A profile column the migration leaves out, or lands on another table, makes every Pulsar
    // profile of an existing store lose its tenant, its namespace or the issuer it mints at.
    #[test]
    fn a_version_nine_file_gains_the_pulsar_columns_and_keeps_its_profiles() {
        let file = TempPath::new("v9");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..9] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 9u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"database\", \"user\", \
                      trust_cert, encrypt, read_only, kind) \
                     VALUES ('', 'broker', 'local', '127.0.0.1', 8080, NULL, '', 0, 0, 1, 'pulsar')",
                    [],
                )
                .expect("profile of the older build");
        }

        let store = Store::open(file.path()).expect("open a version nine store");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11, "the store is on the newest schema");
        let mut broker = store.profiles().expect("profile of the older build")[0].clone();
        assert_eq!(broker.kind, Kind::Pulsar);
        assert_eq!(broker.cfg.tenant, None, "the new column starts empty");

        broker.cfg.tenant = Some("shop".to_owned());
        broker.cfg.namespace = Some("warehouse".to_owned());
        broker.cfg.issuer_url = Some("https://t-signin.example.test/am/oauth2".to_owned());
        broker.cfg.audience = Some("pulsar".to_owned());
        store.save_profile(&broker).expect("save");

        let saved = &store.profiles().expect("profiles after the save")[0];
        assert_eq!(saved.cfg.tenant.as_deref(), Some("shop"));
        assert_eq!(saved.cfg.namespace.as_deref(), Some("warehouse"));
        assert_eq!(
            saved.cfg.issuer_url.as_deref(),
            Some("https://t-signin.example.test/am/oauth2")
        );
        assert_eq!(saved.cfg.audience.as_deref(), Some("pulsar"));
    }

    // A migration script in the wrong slot, or one that only runs on a fresh file, leaves an
    // existing store without the table: every view the user left an index in is gone on the next open.
    #[test]
    fn a_version_ten_file_gains_index_views_and_keeps_its_rows() {
        let file = TempPath::new("v10");
        {
            // A store as the build before this one left it: migrations 1 to 10, version 10.
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..10] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 10u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO recent_objects \
                     (server_name, \"database\", \"schema\", name, last_used) \
                     VALUES ('example.test', 'Sales', 'dbo', 'Contract', 500)",
                    [],
                )
                .expect("row of the older build");
        }

        let store = Store::open(file.path()).expect("open a version ten store");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 11, "the store is on the newest schema");
        assert_eq!(
            store.recent_objects("example.test", 10).expect("recents")["Sales"][0].name,
            "Contract",
            "the rows the older build wrote are kept"
        );

        let view = IndexView {
            hidden: ["customer_id".to_owned()].to_vec(),
            ..IndexView::default()
        };
        store
            .set_index_view("https://example.test:9200", "shop-orders-2026", &view)
            .expect("a view is saved on the migrated store");
        assert_eq!(
            store
                .index_view("https://example.test:9200", "shop-orders-2026")
                .expect("the view of the index"),
            Some(view),
            "and read back"
        );
    }

    // A migration that renumbers profiles strands their keychain entries `profile-<id>`, and one
    // without AUTOINCREMENT lets a profile created after a delete inherit the old password.
    #[test]
    fn a_version_three_file_keeps_profile_ids_and_never_hands_out_a_deleted_id_again() {
        let file = TempPath::new("v3");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..3] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 3u32)
                .expect("older version");
            other
                .execute(
                    "INSERT INTO profiles \
                     (id, folder, name, environment, host, port, \"user\", \
                      trust_cert, encrypt, read_only) \
                     VALUES (5, '', 'local', 'local', 'example.test', 1433, 'sa', 0, 1, 1)",
                    [],
                )
                .expect("profile of the older build");
        }

        let store = Store::open(file.path()).expect("open a version three store");

        let ids = |store: &Store| -> Vec<Option<i64>> {
            store
                .profiles()
                .expect("profiles")
                .iter()
                .map(|profile| profile.id)
                .collect()
        };
        assert_eq!(ids(&store), [Some(5)], "the profile keeps its keychain id");

        let insert = |name: &str| {
            store
                .conn()
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"user\", \
                      trust_cert, encrypt, read_only) \
                     VALUES ('', ?, 'dev', 'example.test', 1433, 'sa', 0, 1, 1)",
                    [name],
                )
                .expect("insert");
            store.conn().last_insert_rowid()
        };
        let six = insert("six");
        store.delete_profile(six).expect("delete");
        let next = insert("next");
        assert_eq!((six, next), (6, 7), "a deleted id is not reused");
    }

    // Settings keyed on a server name belong to no profile once the key is the profile: carrying them
    // over under any id would hand one profile's choice to another, and losing a panel row refolds nothing.
    #[test]
    fn a_version_four_file_drops_server_settings_and_keeps_panel_rows() {
        let file = TempPath::new("v4");
        {
            let other = Connection::open(file.path()).expect("older build opens");
            for script in &MIGRATIONS[..4] {
                other.execute_batch(script).expect("older migration");
            }
            other
                .pragma_update(None, "user_version", 4u32)
                .expect("older version");
            other
                .execute_batch(
                    "INSERT INTO db_settings VALUES ('example.test', 'master', 0); \
                     INSERT INTO db_settings VALUES ('', 'connections', 1);",
                )
                .expect("settings of the older build");
        }

        let store = Store::open(file.path()).expect("open a version four store");

        assert!(store.panel_collapsed("connections").expect("panel"));
        assert_eq!(store.confirm_writes(1, "master").expect("profile"), None);
        let rows: i64 = store
            .conn()
            .query_row("SELECT count(*) FROM db_settings", [], |row| row.get(0))
            .expect("count");
        assert_eq!(rows, 1, "only the panel row survives");
    }

    // Two processes open a fresh file at once: the second must wait, not run the migration twice.
    #[test]
    fn a_second_opener_waits_for_a_migration_another_process_is_running() {
        let file = TempPath::new("race");
        let path = file.path().to_path_buf();

        // Another process: WAL is already on the file and it holds the write lock while migrating.
        let other = Connection::open(&path).expect("other opens first");
        other
            .pragma_update(None, "journal_mode", "WAL")
            .expect("other sets wal");
        other
            .execute_batch("BEGIN IMMEDIATE")
            .expect("other takes the write lock");

        let opener = {
            let path = path.clone();
            std::thread::spawn(move || {
                let store = Store::open(&path).expect("second opener");
                store
                    .conn()
                    .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                    .expect("version")
            })
        };

        std::thread::sleep(std::time::Duration::from_millis(300));
        for script in MIGRATIONS {
            other.execute_batch(script).expect("other migrates");
        }
        other
            .pragma_update(None, "user_version", MIGRATIONS.len() as u32)
            .expect("other records the version");
        other.execute_batch("COMMIT").expect("other commits");

        assert_eq!(
            opener.join().expect("opener thread"),
            MIGRATIONS.len() as u32
        );
    }
}
