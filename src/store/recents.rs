//! The objects the user opened last, kept per database.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Row, params};

use crate::conn::config::DbKey;
use crate::store::db::{Store, StoreError};

/// Recent objects kept for one server: a touch past this drops the oldest uses of that server.
pub const RECENT_ROWS_PER_SERVER: usize = 500;

/// One object the user opened recently, with when they last did it and how often.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentObject {
    /// Schema the object lives in.
    pub schema: String,
    /// Name of the object within its schema.
    pub name: String,
    /// When it was opened last, in unix milliseconds.
    pub last_used: i64,
    /// How often it was opened.
    pub uses: u32,
}

impl Store {
    /// The recent objects of every database on `server_name`, newest first, at most `limit` per database.
    pub fn recent_objects(
        &self,
        server_name: &str,
        limit: usize,
    ) -> Result<BTreeMap<String, Vec<RecentObject>>, StoreError> {
        let mut statement = self.conn().prepare(
            "SELECT \"database\", \"schema\", name, last_used, uses FROM ( \
                 SELECT \"database\", \"schema\", name, last_used, uses, \
                        ROW_NUMBER() OVER (PARTITION BY \"database\" \
                                           ORDER BY last_used DESC, name) AS newest \
                 FROM recent_objects WHERE server_name = ? \
             ) WHERE newest <= ? ORDER BY \"database\", newest",
        )?;
        // The query already groups and orders what the tree wants, so the lists stay as they come in.
        let mut by_database: BTreeMap<String, Vec<RecentObject>> = BTreeMap::new();
        let rows = statement.query_map(
            params![server_name, i64::try_from(limit).unwrap_or(i64::MAX)],
            row_to_recent,
        )?;
        for row in rows {
            let (database, object) = row?;
            by_database.entry(database).or_default().push(object);
        }
        Ok(by_database)
    }

    /// Records one use of `schema`.`name` in the database of `key`, now: the object opened again
    /// counts its use instead of getting a second row, and the server keeps at most
    /// [`RECENT_ROWS_PER_SERVER`] rows, its oldest uses first out.
    pub fn touch_object(&self, key: &DbKey, schema: &str, name: &str) -> Result<(), StoreError> {
        // One transaction: an insert that commits on its own leaves the server over its bound when
        // the pruning that follows it never runs.
        let tx = self.conn().unchecked_transaction()?;
        tx.execute(
            "INSERT INTO recent_objects \
             (server_name, \"database\", \"schema\", name, last_used, uses) \
             VALUES (?, ?, ?, ?, ?, 1) \
             ON CONFLICT (server_name, \"database\", \"schema\", name) DO UPDATE SET \
             last_used = excluded.last_used, uses = uses + 1",
            params![key.server_name, key.database, schema, name, now_ms()],
        )?;
        tx.execute(
            "DELETE FROM recent_objects WHERE server_name = ? AND rowid NOT IN ( \
                 SELECT rowid FROM recent_objects WHERE server_name = ? \
                 ORDER BY last_used DESC, rowid DESC LIMIT ? \
             )",
            params![
                key.server_name,
                key.server_name,
                i64::try_from(RECENT_ROWS_PER_SERVER).unwrap_or(i64::MAX),
            ],
        )?;
        tx.commit()?;
        Ok(())
    }
}

/// The moment an object was opened, in unix milliseconds.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

/// One recent object together with the database it belongs to.
fn row_to_recent(row: &Row<'_>) -> rusqlite::Result<(String, RecentObject)> {
    let uses: i64 = row.get(4)?;
    Ok((
        row.get(0)?,
        RecentObject {
            schema: row.get(1)?,
            name: row.get(2)?,
            last_used: row.get(3)?,
            uses: u32::try_from(uses).unwrap_or(u32::MAX),
        },
    ))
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

    /// One row of the store: `name` of `schema` in `database` on `server_name`, used at `last_used`.
    fn seed(
        store: &Store,
        server_name: &str,
        database: &str,
        schema: &str,
        name: &str,
        last_used: i64,
    ) {
        store
            .conn()
            .execute(
                "INSERT INTO recent_objects \
                 (server_name, \"database\", \"schema\", name, last_used, uses) \
                 VALUES (?, ?, ?, ?, ?, 1)",
                params![server_name, database, schema, name, last_used],
            )
            .expect("a recent object");
    }

    /// Every recent object in the store, whatever the queries below filter on.
    fn all_rows(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare(
                "SELECT server_name || '/' || \"database\" || '.' || \"schema\" || '.' || name \
                      || '=' || uses \
                      FROM recent_objects ORDER BY 1",
            )
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("recents")
    }

    // A plain INSERT, or an INSERT OR REPLACE that starts `uses` over, turns the second opening of
    // a table into a second row or a table that was only opened once.
    #[test]
    fn touching_a_table_twice_keeps_one_row_that_counts_two_uses() {
        let store = Store::open_in_memory().expect("in memory");
        seed(&store, "example.test", "Sales", "dbo", "Contract", 1_000);

        store
            .touch_object(&key("example.test", "Sales"), "dbo", "Contract")
            .expect("the table opened again");

        assert_eq!(
            all_rows(&store),
            ["example.test/Sales.dbo.Contract=2"],
            "one row, its use counted, its time moved to now"
        );
        let last_used: i64 = store
            .conn()
            .query_row(
                "SELECT last_used FROM recent_objects WHERE name = 'Contract'",
                [],
                |row| row.get(0),
            )
            .expect("the row of the table just opened");
        assert!(last_used > 1_000, "the later time is kept: {last_used}");
    }

    // Ordered by name, or limited over the whole server instead of per database, the tree lists the
    // stale tables of one database and none of the next.
    #[test]
    fn recent_objects_lists_each_database_newest_first_up_to_the_limit() {
        let store = Store::open_in_memory().expect("in memory");
        for (database, schema, name, last_used) in [
            ("Sales", "dbo", "Oldest", 300),
            ("Sales", "dbo", "Newest", 500),
            ("Sales", "sales", "Middle", 400),
            ("model", "dbo", "Alone", 100),
        ] {
            seed(&store, "example.test", database, schema, name, last_used);
        }

        let recents = store.recent_objects("example.test", 2).expect("recents");

        let names = |database: &str| -> Vec<&str> {
            recents[database]
                .iter()
                .map(|object| object.name.as_str())
                .collect()
        };
        assert_eq!(names("Sales"), ["Newest", "Middle"], "newest first");
        assert_eq!(
            names("model"),
            ["Alone"],
            "the other database keeps its own"
        );
        assert_eq!(
            recents["Sales"]
                .iter()
                .map(|object| object.last_used)
                .collect::<Vec<_>>(),
            [500, 400],
            "the limit cuts the oldest of that database, not of the server"
        );
    }

    // Without a tiebreak, two tables opened in one moment come back in whatever order the query
    // feels like, so the tree trades their rows between two frames.
    #[test]
    fn tables_used_at_the_same_moment_keep_one_order() {
        let store = Store::open_in_memory().expect("in memory");
        for name in ["Zip", "Contract", "Invoice"] {
            seed(&store, "example.test", "Sales", "dbo", name, 500);
        }

        let recents = store.recent_objects("example.test", 10).expect("recents");

        assert_eq!(
            recents["Sales"]
                .iter()
                .map(|object| object.name.as_str())
                .collect::<Vec<_>>(),
            ["Contract", "Invoice", "Zip"],
            "the same moment is ordered by name"
        );
    }

    // A table that only ever adds rows lets a year of opening tables grow the store for ever: the
    // tree shows ten recent objects, the file keeps every object the user ever opened.
    #[test]
    fn a_touch_past_the_cap_keeps_the_newest_rows_of_that_server() {
        let store = Store::open_in_memory().expect("in memory");
        for n in 0..600 {
            store
                .touch_object(&key("example.test", "Sales"), "dbo", &format!("T{n:03}"))
                .expect("the table opened");
        }
        for n in 0..3 {
            seed(
                &store,
                "other.example.test",
                "Sales",
                "dbo",
                &format!("Keep{n}"),
                1,
            );
        }

        let rows = all_rows(&store);
        let ours: Vec<&str> = rows
            .iter()
            .map(String::as_str)
            .filter(|row| row.starts_with("example.test/"))
            .collect();
        assert_eq!(
            rows.len() - ours.len(),
            3,
            "another server keeps every row it has"
        );
        assert_eq!(
            ours.len(),
            RECENT_ROWS_PER_SERVER,
            "the server keeps its bound, not one row per table it ever opened"
        );
        assert_eq!(
            ours.first().copied().expect("the oldest kept"),
            "example.test/Sales.dbo.T100=1",
            "the oldest uses of that server went first"
        );
        assert_eq!(
            ours.last().copied().expect("the newest kept"),
            "example.test/Sales.dbo.T599=1",
            "what the user opened last stays"
        );
    }

    // Without the server in its WHERE, or keyed on less than server, database, schema and name,
    // another server's or database's tables surface in this tree.
    #[test]
    fn recent_objects_never_returns_another_servers_rows() {
        let store = Store::open_in_memory().expect("in memory");
        seed(&store, "example.test", "Sales", "dbo", "Ours", 100);
        seed(&store, "other.example.test", "Sales", "dbo", "Theirs", 200);
        seed(&store, "example.test", "model", "dbo", "Ours", 300);

        let ours = store.recent_objects("example.test", 10).expect("recents");
        assert_eq!(
            ours.keys().map(String::as_str).collect::<Vec<_>>(),
            ["Sales", "model"],
            "one entry per database of this server"
        );
        assert_eq!(ours["Sales"][0].name, "Ours");
        assert_eq!(
            ours["model"][0].name, "Ours",
            "a name in two databases is two rows"
        );
        assert!(
            store
                .recent_objects("nothing.example.test", 10)
                .expect("recents")
                .is_empty(),
            "a server without recents has no entry at all"
        );
    }
}
