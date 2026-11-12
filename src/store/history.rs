//! What has run in a database: when, how often, and which entries are favorites.

use rusqlite::{OptionalExtension, Row, params};

use crate::conn::config::DbKey;
use crate::store::db::{Store, StoreError};

/// Days of history kept when the user set no retention.
pub const DEFAULT_RETENTION_DAYS: u32 = 90;

/// The `app_settings` name of the retention.
const RETENTION_SETTING: &str = "history_retention_days";

/// Milliseconds in a day.
const DAY_MS: i64 = 86_400_000;

/// One query in the history of one database.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    /// Row in the store.
    pub id: i64,
    /// The SQL that ran, trimmed.
    pub sql: String,
    /// When it last ran, in unix milliseconds.
    pub last_run: i64,
    /// How often this exact SQL has run in this database.
    pub run_count: u32,
    /// Whether the user starred it; starred entries lead the list.
    pub favorite: bool,
}

impl Store {
    /// Records that `sql` ran in this database at `now_ms`: the same text again counts the existing
    /// entry instead of adding a second one; blank SQL is not recorded.
    pub fn record_query(&self, key: &DbKey, sql: &str, now_ms: i64) -> Result<(), StoreError> {
        let sql = sql.trim();
        if sql.is_empty() {
            return Ok(());
        }
        self.conn().execute(
            "INSERT INTO history \
             (server_name, \"database\", sql, first_run, last_run, run_count, favorite) \
             VALUES (?, ?, ?, ?, ?, 1, 0) \
             ON CONFLICT (server_name, \"database\", sql) DO UPDATE SET \
             last_run = excluded.last_run, run_count = run_count + 1",
            params![key.server_name, key.database, sql, now_ms, now_ms],
        )?;
        Ok(())
    }

    /// The history of this database: favorites first, then newest, at most `limit` entries.
    /// `filter` is a case-insensitive substring of the SQL, "" matching every entry.
    pub fn history(
        &self,
        key: &DbKey,
        filter: &str,
        limit: usize,
    ) -> Result<Vec<HistoryEntry>, StoreError> {
        let mut statement = self.conn().prepare(
            "SELECT id, sql, last_run, run_count, favorite FROM history \
             WHERE server_name = ? AND \"database\" = ? AND sql LIKE ? ESCAPE '\\' \
             ORDER BY favorite DESC, last_run DESC, id DESC LIMIT ?",
        )?;
        let entries = statement
            .query_map(
                params![
                    key.server_name,
                    key.database,
                    contains(filter),
                    i64::try_from(limit).unwrap_or(i64::MAX),
                ],
                row_to_entry,
            )?
            .collect::<Result<Vec<HistoryEntry>, rusqlite::Error>>()?;
        Ok(entries)
    }

    /// Stars or unstars one history entry; an id that is no longer in the store is Ok.
    pub fn set_history_favorite(&self, id: i64, favorite: bool) -> Result<(), StoreError> {
        self.conn().execute(
            "UPDATE history SET favorite = ? WHERE id = ?",
            params![favorite, id],
        )?;
        Ok(())
    }

    /// Days a history entry is kept after it last ran; 0 keeps everything.
    pub fn history_retention_days(&self) -> Result<u32, StoreError> {
        let stored = self
            .conn()
            .query_row(
                "SELECT value FROM app_settings WHERE name = ?",
                [RETENTION_SETTING],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(stored
            .and_then(|text| text.parse().ok())
            .unwrap_or(DEFAULT_RETENTION_DAYS))
    }

    /// Stores how many days a history entry is kept; 0 keeps everything.
    pub fn set_history_retention_days(&self, days: u32) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO app_settings (name, value) VALUES (?, ?) \
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![RETENTION_SETTING, days.to_string()],
        )?;
        Ok(())
    }

    /// Deletes the entries that last ran more than the retention before `now_ms` and returns how
    /// many went; starred entries stay.
    pub fn prune_history(&self, now_ms: i64) -> Result<usize, StoreError> {
        let days = self.history_retention_days()?;
        if days == 0 {
            return Ok(0);
        }
        let cutoff = now_ms.saturating_sub(i64::from(days).saturating_mul(DAY_MS));
        Ok(self.conn().execute(
            "DELETE FROM history WHERE favorite = 0 AND last_run < ?",
            [cutoff],
        )?)
    }

    /// Removes one history entry; an id that is no longer in the store is Ok.
    pub fn delete_history(&self, id: i64) -> Result<(), StoreError> {
        self.conn()
            .execute("DELETE FROM history WHERE id = ?", [id])?;
        Ok(())
    }
}

/// One history row.
fn row_to_entry(row: &Row<'_>) -> rusqlite::Result<HistoryEntry> {
    Ok(HistoryEntry {
        id: row.get(0)?,
        sql: row.get(1)?,
        last_run: row.get(2)?,
        run_count: row.get(3)?,
        favorite: row.get(4)?,
    })
}

/// `filter` as a LIKE pattern: somewhere in the SQL, with the LIKE wildcards escaped so they match
/// themselves.
fn contains(filter: &str) -> String {
    let mut pattern = String::with_capacity(filter.len() + 2);
    pattern.push('%');
    for character in filter.chars() {
        if matches!(character, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(server_name: &str, database: &str) -> DbKey {
        DbKey {
            server_name: server_name.into(),
            database: database.into(),
        }
    }

    // Old entries keep the history from growing for ever; a starred one is kept on purpose, and a
    // retention of 0 is "keep all".
    #[test]
    fn entries_older_than_the_retention_are_pruned() {
        let store = Store::open_in_memory().expect("store");
        let db = key("srv", "db");
        let now = 1_000 * DAY_MS;
        store
            .record_query(&db, "old", now - 91 * DAY_MS)
            .expect("old");
        store
            .record_query(&db, "starred", now - 200 * DAY_MS)
            .expect("starred");
        store
            .record_query(&db, "fresh", now - 89 * DAY_MS)
            .expect("fresh");
        let starred = store.history(&db, "starred", 1).expect("history")[0].id;
        store.set_history_favorite(starred, true).expect("star");

        assert_eq!(store.history_retention_days().expect("days"), 90);
        assert_eq!(store.prune_history(now).expect("prune"), 1);
        let kept: Vec<String> = store
            .history(&db, "", 10)
            .expect("history")
            .into_iter()
            .map(|e| e.sql)
            .collect();
        assert_eq!(kept, ["starred", "fresh"]);

        assert_eq!(store.prune_history(now).expect("prune"), 0);
        store
            .record_query(&db, "edge", now - 90 * DAY_MS)
            .expect("edge");
        assert_eq!(
            store.prune_history(now).expect("prune"),
            0,
            "exactly 90 days stays"
        );

        store
            .conn()
            .execute(
                "INSERT INTO app_settings (name, value) VALUES (?, 'x')",
                [RETENTION_SETTING],
            )
            .expect("garbage");
        assert_eq!(store.history_retention_days().expect("days"), 90);

        store.set_history_retention_days(7).expect("set");
        assert_eq!(store.prune_history(now).expect("prune"), 2);
        store.set_history_retention_days(0).expect("set");
        assert_eq!(store.prune_history(now + 5_000 * DAY_MS).expect("prune"), 0);
    }

    /// The history of `key` as one line per entry: `sql|last_run|run_count|favorite`.
    fn rows(store: &Store, key: &DbKey) -> Vec<String> {
        store
            .history(key, "", 100)
            .expect("history")
            .into_iter()
            .map(|entry| {
                format!(
                    "{}|{}|{}|{}",
                    entry.sql, entry.last_run, entry.run_count, entry.favorite
                )
            })
            .collect()
    }

    /// Every row in the store as `sql|first_run|run_count`: first_run is what `history` does not show.
    fn stored(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare("SELECT sql, first_run, run_count FROM history ORDER BY id")
            .expect("statement");
        statement
            .query_map([], |row| {
                Ok(format!(
                    "{}|{}|{}",
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?
                ))
            })
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("stored")
    }

    // An INSERT without its upsert duplicates the query; an upsert that also sets first_run or favorite
    // loses the age of the query or the star the user put on it.
    #[test]
    fn record_query_counts_the_same_sql_and_keeps_first_run_and_favorite() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");

        store
            .record_query(&database, "SELECT 1", 100)
            .expect("first");
        store
            .record_query(&database, "SELECT 1", 200)
            .expect("second");
        let id = store.history(&database, "", 100).expect("history")[0].id;
        store.set_history_favorite(id, true).expect("star");
        store
            .record_query(&database, "SELECT 1", 300)
            .expect("third");

        assert_eq!(rows(&store, &database), ["SELECT 1|300|3|true"]);
        assert_eq!(stored(&store), ["SELECT 1|100|3"]);
    }

    // Untrimmed, the same query run with the editor's trailing newline or its indentation becomes a
    // second entry the user has to star twice.
    #[test]
    fn record_query_trims_the_sql_into_one_entry() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");

        store
            .record_query(&database, "  SELECT 1\n", 100)
            .expect("indented");
        store
            .record_query(&database, "SELECT 1", 200)
            .expect("plain");

        assert_eq!(rows(&store, &database), ["SELECT 1|200|2|false"]);
    }

    // Ctrl+Enter on an empty editor, or a run of nothing but whitespace, would otherwise fill the
    // history with entries that cannot be re-run.
    #[test]
    fn record_query_skips_blank_sql() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");

        store.record_query(&database, "", 100).expect("empty");
        store
            .record_query(&database, "  \n\t ", 200)
            .expect("whitespace");

        assert!(rows(&store, &database).is_empty());
        assert!(stored(&store).is_empty());
    }

    // Keyed on the profile instead of the server and database, or a WHERE that leaves out one of the
    // two columns, history shows another database's queries or hides its own.
    #[test]
    fn history_covers_only_its_own_server_and_database() {
        let store = Store::open_in_memory().expect("in memory");
        for (server, database) in [
            ("example.test", "master"),
            ("example.test", "model"),
            ("other.example.test", "master"),
        ] {
            store
                .record_query(&key(server, database), "SELECT 1", 100)
                .expect("record");
        }
        store
            .record_query(&key("example.test", "msdb"), "SELECT 2", 100)
            .expect("record");

        assert_eq!(
            rows(&store, &key("example.test", "master")),
            ["SELECT 1|100|1|false"]
        );
        assert_eq!(
            rows(&store, &key("other.example.test", "master")),
            ["SELECT 1|100|1|false"]
        );
        assert_eq!(
            rows(&store, &key("example.test", "msdb")),
            ["SELECT 2|100|1|false"]
        );
        assert!(rows(&store, &key("missing.example.test", "master")).is_empty());
    }

    // Ordered by last_run alone a starred query scrolls off the top of the panel; without a tiebreak
    // two queries of the same second swap places between two frames; without LIMIT the panel loads
    // the whole log.
    #[test]
    fn history_orders_favorites_first_then_newest_then_latest_id_and_cuts_at_limit() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");
        for (sql, last_run) in [
            ("SELECT oldest", 100),
            ("SELECT starred", 200),
            ("SELECT newest", 300),
            ("SELECT tied", 300),
        ] {
            store
                .record_query(&database, sql, last_run)
                .expect("record");
        }
        let starred = store.history(&database, "starred", 100).expect("history")[0].id;
        store.set_history_favorite(starred, true).expect("star");

        let order = store
            .history(&database, "", 100)
            .expect("history")
            .into_iter()
            .map(|entry| entry.sql)
            .collect::<Vec<_>>();
        assert_eq!(
            order,
            [
                "SELECT starred",
                "SELECT tied",
                "SELECT newest",
                "SELECT oldest"
            ]
        );

        let cut = store
            .history(&database, "", 2)
            .expect("history")
            .into_iter()
            .map(|entry| entry.sql)
            .collect::<Vec<_>>();
        assert_eq!(cut, ["SELECT starred", "SELECT tied"]);
    }

    // A filter matched with =, GLOB or a case-sensitive COLLATE BINARY hides the query the user is
    // looking for because the editor keeps the keywords as typed.
    #[test]
    fn history_filter_is_a_case_insensitive_substring() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");
        for sql in [
            "SELECT * FROM dbo.Orders",
            "select 1",
            "SELECT name FROM sys.databases",
        ] {
            store.record_query(&database, sql, 100).expect("record");
        }

        let filtered = |filter: &str| {
            store
                .history(&database, filter, 100)
                .expect("history")
                .into_iter()
                .map(|entry| entry.sql)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            filtered("select"),
            [
                "SELECT name FROM sys.databases",
                "select 1",
                "SELECT * FROM dbo.Orders"
            ]
        );
        assert_eq!(filtered("ORDERS"), ["SELECT * FROM dbo.Orders"]);
        assert_eq!(filtered("orders"), ["SELECT * FROM dbo.Orders"]);
        assert!(filtered("nothing").is_empty());
    }

    // Unescaped, a filter of `%` matches every entry and `_` matches any query of one character, so
    // the filter box cannot find the wildcard it typed.
    #[test]
    fn history_filter_matches_wildcards_literally() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");
        for sql in [
            "SELECT 100%",
            "SELECT a_b",
            "SELECT aXb",
            r"SELECT a\b",
            "SELECT ab",
        ] {
            store.record_query(&database, sql, 100).expect("record");
        }

        let filtered = |filter: &str| {
            store
                .history(&database, filter, 100)
                .expect("history")
                .into_iter()
                .map(|entry| entry.sql)
                .collect::<Vec<_>>()
        };
        assert_eq!(filtered("%"), ["SELECT 100%"]);
        assert_eq!(filtered("_"), ["SELECT a_b"]);
        assert_eq!(filtered(r"a\b"), [r"SELECT a\b"]);
    }

    // An UPDATE without its WHERE restars the whole history; one keyed on the SQL instead of the id
    // restars the entry of another database that happens to hold the same text.
    #[test]
    fn set_history_favorite_changes_only_its_entry() {
        let store = Store::open_in_memory().expect("in memory");
        let database = key("example.test", "master");
        for sql in ["SELECT 1", "SELECT 2", "SELECT 3"] {
            store.record_query(&database, sql, 100).expect("record");
        }
        let entries = store.history(&database, "", 100).expect("history");
        let (starred, other) = (entries[0].id, entries[1].id);
        assert_eq!(entries[0].sql, "SELECT 3");

        store.set_history_favorite(starred, true).expect("star");
        assert_eq!(
            rows(&store, &database),
            [
                "SELECT 3|100|1|true",
                "SELECT 2|100|1|false",
                "SELECT 1|100|1|false"
            ]
        );

        store
            .set_history_favorite(other, false)
            .expect("unstar another");
        store.set_history_favorite(-1, true).expect("missing id");
        assert_eq!(
            rows(&store, &database),
            [
                "SELECT 3|100|1|true",
                "SELECT 2|100|1|false",
                "SELECT 1|100|1|false"
            ]
        );
    }

    // A DELETE without its WHERE empties the history of the whole store when the user removes one
    // query; one keyed on the SQL removes the entry of another database too.
    #[test]
    fn delete_history_removes_only_its_entry() {
        let store = Store::open_in_memory().expect("in memory");
        let master = key("example.test", "master");
        let model = key("example.test", "model");
        store
            .record_query(&master, "SELECT 1", 100)
            .expect("record");
        store
            .record_query(&master, "SELECT 2", 200)
            .expect("record");
        store.record_query(&model, "SELECT 1", 100).expect("record");
        let doomed = store.history(&master, "SELECT 1", 100).expect("history")[0].id;

        store.delete_history(doomed).expect("delete");
        store.delete_history(doomed).expect("already gone");
        store.delete_history(-1).expect("missing id");

        assert_eq!(rows(&store, &master), ["SELECT 2|200|1|false"]);
        assert_eq!(rows(&store, &model), ["SELECT 1|100|1|false"]);
    }
}
