//! The tables the user starred in a database.

use std::collections::BTreeMap;

use rusqlite::Row;

use crate::conn::config::DbKey;
use crate::store::db::{Store, StoreError};

/// A table in one database, named the way the explorer shows it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TableRef {
    /// Schema the table lives in, "dbo" unless the server says otherwise.
    pub schema: String,
    /// Name of the table within its schema.
    pub name: String,
}

impl Store {
    /// Favorite tables of every database on `server_name`, by database, each list sorted.
    pub fn favorite_tables(
        &self,
        server_name: &str,
    ) -> Result<BTreeMap<String, Vec<TableRef>>, StoreError> {
        let mut statement = self.conn().prepare(
            "SELECT \"database\", \"schema\", name FROM favorite_tables \
             WHERE server_name = ? ORDER BY \"database\", \"schema\", name",
        )?;
        // The query already runs in the order the explorer wants, so the lists stay as they come in.
        let mut by_database: BTreeMap<String, Vec<TableRef>> = BTreeMap::new();
        for row in statement.query_map([server_name], row_to_starred)? {
            let (database, table) = row?;
            by_database.entry(database).or_default().push(table);
        }
        Ok(by_database)
    }

    /// Stars `table` in the database of `key`, or removes its star; a star that is not there is Ok.
    pub fn set_favorite_table(
        &self,
        key: &DbKey,
        table: &TableRef,
        favorite: bool,
    ) -> Result<(), StoreError> {
        let statement = if favorite {
            "INSERT OR IGNORE INTO favorite_tables \
             (server_name, \"database\", \"schema\", name) VALUES (?, ?, ?, ?)"
        } else {
            "DELETE FROM favorite_tables \
             WHERE server_name = ? AND \"database\" = ? AND \"schema\" = ? AND name = ?"
        };
        self.conn().execute(
            statement,
            [
                key.server_name.as_str(),
                key.database.as_str(),
                table.schema.as_str(),
                table.name.as_str(),
            ],
        )?;
        Ok(())
    }
}

/// One starred table together with the database it belongs to.
fn row_to_starred(row: &Row<'_>) -> rusqlite::Result<(String, TableRef)> {
    Ok((
        row.get(0)?,
        TableRef {
            schema: row.get(1)?,
            name: row.get(2)?,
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

    fn table(schema: &str, name: &str) -> TableRef {
        TableRef {
            schema: schema.into(),
            name: name.into(),
        }
    }

    /// Every star in the store, whatever the queries below filter on.
    fn all_stars(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare(
                "SELECT server_name || '/' || \"database\" || '.' || \"schema\" || '.' || name \
                      FROM favorite_tables ORDER BY 1",
            )
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("stars")
    }

    // A plain INSERT makes the second star on the same table a UNIQUE violation the explorer shows as a failure.
    #[test]
    fn starring_a_table_twice_keeps_one_star() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .set_favorite_table(
                &key("example.test", "master"),
                &table("dbo", "Orders"),
                true,
            )
            .expect("first star");
        store
            .set_favorite_table(
                &key("example.test", "master"),
                &table("dbo", "Orders"),
                true,
            )
            .expect("second star on the same table");

        assert_eq!(
            all_stars(&store),
            ["example.test/master.dbo.Orders"],
            "one row per starred table"
        );
    }

    // A DELETE keyed on less than all four columns also unstars the same table on another server,
    // or the same name in another schema or database.
    #[test]
    fn unstarring_removes_only_the_one_table() {
        let store = Store::open_in_memory().expect("in memory");
        for (server, database, table) in [
            ("example.test", "master", table("dbo", "Orders")),
            ("example.test", "master", table("sales", "Orders")),
            ("example.test", "model", table("dbo", "Orders")),
            ("other.example.test", "master", table("dbo", "Orders")),
        ] {
            store
                .set_favorite_table(&key(server, database), &table, true)
                .expect("star");
        }

        store
            .set_favorite_table(
                &key("example.test", "master"),
                &table("dbo", "Orders"),
                false,
            )
            .expect("unstar");

        assert_eq!(
            all_stars(&store),
            [
                "example.test/master.sales.Orders",
                "example.test/model.dbo.Orders",
                "other.example.test/master.dbo.Orders",
            ],
            "the star of another server, database or schema survives"
        );
    }

    // A DELETE that reports the number of rows it changed turns unstarred-once-more into an error.
    #[test]
    fn unstarring_a_table_that_is_not_starred_is_ok() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .set_favorite_table(
                &key("example.test", "master"),
                &table("dbo", "Missing"),
                false,
            )
            .expect("unstar of a table that was never starred");

        assert!(all_stars(&store).is_empty());
    }

    // Keyed on the table instead of its database, or ordered by name alone, the lists lose their grouping or order.
    #[test]
    fn favorite_tables_groups_by_database_and_sorts_each_list_by_schema_then_name() {
        let store = Store::open_in_memory().expect("in memory");
        for (database, table) in [
            ("master", table("sales", "Accounts")),
            ("model", table("dbo", "Orders")),
            ("master", table("dbo", "Zip")),
            ("master", table("dbo", "Accounts")),
            ("master", table("dbo", "Abet")),
        ] {
            store
                .set_favorite_table(&key("example.test", database), &table, true)
                .expect("star");
        }

        let favorites = store.favorite_tables("example.test").expect("favorites");

        let expected: BTreeMap<String, Vec<TableRef>> = [
            (
                "master".into(),
                vec![
                    table("dbo", "Abet"),
                    table("dbo", "Accounts"),
                    table("dbo", "Zip"),
                    table("sales", "Accounts"),
                ],
            ),
            ("model".into(), vec![table("dbo", "Orders")]),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            favorites, expected,
            "one entry per database, each list by schema then name"
        );
    }

    // Without the server in its WHERE, a second server's stars surface in this server's explorer.
    #[test]
    fn favorite_tables_never_returns_another_servers_stars() {
        let store = Store::open_in_memory().expect("in memory");
        store
            .set_favorite_table(&key("example.test", "master"), &table("dbo", "Ours"), true)
            .expect("our star");
        store
            .set_favorite_table(
                &key("other.example.test", "master"),
                &table("dbo", "Theirs"),
                true,
            )
            .expect("star on another server");

        let ours: BTreeMap<String, Vec<TableRef>> = [("master".into(), vec![table("dbo", "Ours")])]
            .into_iter()
            .collect();
        assert_eq!(
            store.favorite_tables("example.test").expect("favorites"),
            ours
        );
        assert_eq!(
            store
                .favorite_tables("nothing.example.test")
                .expect("favorites"),
            BTreeMap::new(),
            "a server without stars has no entry at all"
        );
    }
}
