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

    /// The objects the store holds for `server_name`, as `database.schema.name`, whatever the
    /// queries below filter on.
    fn kept(store: &Store, server_name: &str) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare(
                "SELECT \"database\" || '.' || \"schema\" || '.' || name \
                      FROM recent_objects WHERE server_name = ? ORDER BY 1",
            )
            .expect("statement");
        statement
            .query_map([server_name], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("recents")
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

    // A bound kept by rowid, or one that forgets the server, throws out what the user opened last
    // and takes another server's rows with it.
    #[test]
    fn a_touch_past_the_cap_keeps_the_newest_uses_of_that_server_only() {
        let store = Store::open_in_memory().expect("in memory");
        // Another server, older than every use below: its rows are there while every prune runs.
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
        // This server, filled to its bound oldest first and then with one row inserted last but
        // opened longest ago: the order rows went in must not agree with the order they were opened.
        for n in 0..RECENT_ROWS_PER_SERVER - 1 {
            seed(
                &store,
                "example.test",
                "Sales",
                "dbo",
                &format!("Old{n:03}"),
                1_000 + n as i64,
            );
        }
        seed(&store, "example.test", "Sales", "dbo", "Stale", 1);

        store
            .touch_object(&key("example.test", "Sales"), "dbo", "Fresh")
            .expect("the table opened");
        let ours = kept(&store, "example.test");
        assert_eq!(
            ours.len(),
            RECENT_ROWS_PER_SERVER,
            "the server keeps its bound, not one row per table it ever opened"
        );
        assert!(
            !ours.iter().any(|object| object == "Sales.dbo.Stale"),
            "the row inserted last but opened longest ago is the one that goes"
        );
        assert!(
            ours.iter().any(|object| object == "Sales.dbo.Old498"),
            "and the row inserted before it, opened a moment later, stays"
        );
        assert!(
            ours.iter().any(|object| object == "Sales.dbo.Fresh"),
            "what the user opened now is kept"
        );

        store
            .touch_object(&key("example.test", "Sales"), "dbo", "Fresher")
            .expect("another table opened");
        let ours = kept(&store, "example.test");
        assert!(
            !ours.iter().any(|object| object == "Sales.dbo.Old000"),
            "the next touch takes the next oldest use, not the next row that was inserted"
        );
        assert!(
            ours.iter().any(|object| object == "Sales.dbo.Old001"),
            "which is the one the user opened before that"
        );
        assert_eq!(
            kept(&store, "other.example.test").len(),
            3,
            "another server keeps every row it has, older as they are"
        );
    }

    // A bound that prunes whatever the count, or an opening again that adds a second row, throws
    // out the table the user opens every day once the server reaches its bound.
    #[test]
    fn a_touch_under_the_cap_adds_a_row_and_at_the_cap_renews_without_evicting() {
        let store = Store::open_in_memory().expect("in memory");
        seed(&store, "example.test", "Sales", "dbo", "Contract", 1_000);
        seed(&store, "example.test", "Sales", "dbo", "Invoice", 1_100);

        store
            .touch_object(&key("example.test", "Sales"), "dbo", "Shipment")
            .expect("a table opened under the bound");
        assert_eq!(
            kept(&store, "example.test").len(),
            3,
            "under the bound a touch only adds a row"
        );

        for n in 0..RECENT_ROWS_PER_SERVER - 3 {
            seed(
                &store,
                "example.test",
                "Sales",
                "dbo",
                &format!("T{n:03}"),
                1_200 + n as i64,
            );
        }
        store
            .touch_object(&key("example.test", "Sales"), "dbo", "Contract")
            .expect("a table opened again at the bound");
        assert_eq!(
            kept(&store, "example.test").len(),
            RECENT_ROWS_PER_SERVER,
            "opening a table again at the bound adds no row and takes none"
        );

        store
            .touch_object(&key("example.test", "Sales"), "dbo", "Newcomer")
            .expect("a new table past the bound");
        let ours = kept(&store, "example.test");
        assert!(
            ours.iter().any(|object| object == "Sales.dbo.Contract"),
            "the table opened again is the newest of its kind and stays"
        );
        assert!(
            !ours.iter().any(|object| object == "Sales.dbo.Invoice"),
            "the oldest use of the server is what the new table costs"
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
