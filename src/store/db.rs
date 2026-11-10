//! Opening the store file and keeping its schema up to date.

use std::io;
use std::path::Path;
use std::time::Duration;

use directories::ProjectDirs;
use rusqlite::Connection;

/// What can go wrong opening or keeping the local store.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// SQLite refused a statement or a pragma.
    #[error("store: {0}")]
    Sql(#[from] rusqlite::Error),
    /// The file or its directory could not be reached, or the store is newer than this build.
    #[error("store: {0}")]
    Io(#[from] io::Error),
    /// This system gave us no data directory to keep the store in.
    #[error("store: no data directory on this system")]
    NoDataDir,
}

/// How long a write waits for another connection to release the file.
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);

/// The schema, one script per version; `PRAGMA user_version` counts the scripts already run.
const MIGRATIONS: &[&str] = &[r#"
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
"#];

/// The local SQLite file holding profiles, query history and favorite tables.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens the store at `<data dir>/mssql-ui/store.sqlite3`, creating the directory.
    pub fn open_default() -> Result<Self, StoreError> {
        let dirs = ProjectDirs::from("", "", "mssql-ui").ok_or(StoreError::NoDataDir)?;
        Self::open(&dirs.data_dir().join("store.sqlite3"))
    }

    /// Opens the store file at `path`, creating it and any missing parent directory.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let store = Self {
            conn: Connection::open(path)?,
        };
        // WAL belongs to the file, so it is set only where there is a file.
        store.conn().pragma_update(None, "journal_mode", "WAL")?;
        configure(store.conn())?;
        Ok(store)
    }

    /// Opens a store that lives only in memory, for tests and throwaway runs.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let store = Self {
            conn: Connection::open_in_memory()?,
        };
        configure(store.conn())?;
        Ok(store)
    }

    /// The connection the sibling store modules run their queries on.
    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }
}

/// The settings every connection needs however it was opened, then the migrations it is behind on.
fn configure(conn: &Connection) -> Result<(), StoreError> {
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(conn)
}

/// Runs every migration the store has not seen yet in one transaction, then records the version.
fn migrate(conn: &Connection) -> Result<(), StoreError> {
    let version =
        conn.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))? as usize;
    if version > MIGRATIONS.len() {
        return Err(StoreError::Io(io::Error::other(
            "store was written by a newer mssql-ui",
        )));
    }
    if version == MIGRATIONS.len() {
        return Ok(());
    }

    // One transaction for all pending scripts: a migration cut short must leave the store at the
    // version it was, so the next open runs it again instead of trusting a half-built schema.
    let tx = conn.unchecked_transaction()?;
    for script in &MIGRATIONS[version..] {
        tx.execute_batch(script)?;
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len() as u32)?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A path in the temp dir, unique per test, with everything under it removed on drop.
    struct TempPath(PathBuf);

    impl TempPath {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(1);
            let path = std::env::temp_dir().join(format!(
                "mssql-ui-store-{}-{tag}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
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
                let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display()));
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

    // WAL, foreign keys and the busy timeout are per connection: an open that forgets them leaves
    // the file in the crash-unsafe rollback journal and a second writer failing on SQLITE_BUSY.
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

    // user_version is the only mark that a migration ran: without it the next open runs the script
    // again and dies on CREATE TABLE, and a script that lost a table leaves later cards without one.
    #[test]
    fn migration_one_creates_the_three_tables_and_records_version_one() {
        let store = Store::open_in_memory().expect("in memory");

        assert_eq!(
            names(
                store.conn(),
                "SELECT name FROM sqlite_master \
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name"
            ),
            ["favorite_tables", "history", "profiles"]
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
        assert_eq!(version, 1);
    }

    // The unique key is what makes a re-run bump an entry instead of listing the query twice, and the
    // index is what keeps one database's history from scanning every entry of every server.
    #[test]
    fn history_holds_one_entry_per_database_and_sql_and_indexes_by_last_run() {
        let store = Store::open_in_memory().expect("in memory");
        let run = |sql: &str| {
            store.conn().execute(
                "INSERT INTO history \
                 (server_name, \"database\", sql, first_run, last_run, run_count, favorite) \
                 VALUES ('example.test', 'master', ?, 1, 1, 1, 0)",
                [sql],
            )
        };

        assert!(run("SELECT 1").is_ok());
        assert!(run("SELECT 1").is_err());
        assert!(run("SELECT 2").is_ok());

        assert_eq!(
            names(
                store.conn(),
                "SELECT group_concat(name, ',') FROM pragma_index_info('history_by_database')"
            ),
            ["server_name,database,last_run"]
        );
    }

    // A reopen that re-ran migration 1 fails on CREATE TABLE; one that opened a different file than
    // it wrote loses every profile the user saved.
    #[test]
    fn reopening_the_same_file_keeps_its_rows_and_skips_finished_migrations() {
        let file = TempPath::new("reopen");
        {
            let store = Store::open(file.path()).expect("open");
            store
                .conn()
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"user\", trust_cert, encrypt, read_only) \
                     VALUES ('', 'local', 'local', 'example.test', 1433, 'sa', 0, 1, 1)",
                    [],
                )
                .expect("insert");
        }

        let store = Store::open(file.path()).expect("reopen");

        let rows: i64 = store
            .conn()
            .query_row("SELECT count(*) FROM profiles", [], |row| row.get(0))
            .expect("count");
        assert_eq!(rows, 1);
    }

    // A store from a newer build holds tables and columns this build does not know; opening it
    // quietly would rewrite the file in the old shape and drop what it cannot express.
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

        assert!(
            matches!(&error, StoreError::Io(io)
                if io.to_string() == "store was written by a newer mssql-ui"),
            "{error}"
        );
    }

    // On a first run the data directory does not exist and SQLite only creates the file: without the
    // directory open fails with SQLITE_CANTOPEN and the app starts without a store.
    #[test]
    fn open_creates_a_missing_parent_directory() {
        let base = TempPath::new("nested");
        let path = base.path().join("deeper/store.sqlite3");

        let store = Store::open(&path).expect("open into a missing directory");

        let version: u32 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, 1);
    }
}
