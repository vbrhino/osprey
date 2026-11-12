//! The stored confirm-before-write setting of a database and the folded state of the side panels.

use rusqlite::{OptionalExtension, params};

use crate::conn::config::DbKey;
use crate::store::db::{Store, StoreError};

/// The `db_settings` server name that marks a row as a panel's, not a database's.
const PANEL_ROWS: &str = "";

impl Store {
    /// Whether the panel `name` was left folded away; false = never folded.
    pub fn panel_collapsed(&self, name: &str) -> Result<bool, StoreError> {
        Ok(self
            .confirm_writes(&DbKey {
                server_name: PANEL_ROWS.into(),
                database: name.into(),
            })?
            .unwrap_or(false))
    }

    /// Stores whether the panel `name` is folded away.
    pub fn set_panel_collapsed(&self, name: &str, collapsed: bool) -> Result<(), StoreError> {
        self.set_confirm_writes(
            &DbKey {
                server_name: PANEL_ROWS.into(),
                database: name.into(),
            },
            collapsed,
        )
    }

    /// The stored confirm-before-write setting of a database; None = never set.
    pub fn confirm_writes(&self, key: &DbKey) -> Result<Option<bool>, StoreError> {
        let setting = self
            .conn()
            .query_row(
                "SELECT confirm_writes FROM db_settings \
                 WHERE server_name = ? AND \"database\" = ?",
                params![key.server_name, key.database],
                |row| row.get::<_, bool>(0),
            )
            .optional()?;
        Ok(setting)
    }

    /// Stores whether writes to this database are confirmed before they run.
    pub fn set_confirm_writes(&self, key: &DbKey, on: bool) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO db_settings (server_name, \"database\", confirm_writes) \
             VALUES (?, ?, ?) \
             ON CONFLICT (server_name, \"database\") DO UPDATE SET \
             confirm_writes = excluded.confirm_writes",
            params![key.server_name, key.database, on],
        )?;
        Ok(())
    }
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

    /// Every setting in the store, whatever the queries below filter on.
    fn all_settings(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare(
                "SELECT server_name || '/' || \"database\" || '=' || confirm_writes \
                      FROM db_settings ORDER BY 1",
            )
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("settings")
    }

    // Reading a database that was never set as off loses the difference the app acts on:
    // an unset Acceptance database is switched on, a database the user switched off is not.
    #[test]
    fn confirm_writes_tells_never_set_apart_from_off() {
        let store = Store::open_in_memory().expect("in memory");
        let key = key("example.test", "master");

        assert_eq!(store.confirm_writes(&key).expect("never set"), None);

        store.set_confirm_writes(&key, true).expect("on");
        assert_eq!(store.confirm_writes(&key).expect("on"), Some(true));

        store.set_confirm_writes(&key, false).expect("off");
        assert_eq!(store.confirm_writes(&key).expect("off"), Some(false));
        assert_eq!(all_settings(&store), ["example.test/master=0"]);
    }

    // A plain INSERT turns the second change of the same database into a UNIQUE violation the UI shows as a failure.
    #[test]
    fn setting_confirm_writes_twice_keeps_one_row_with_the_last_value() {
        let store = Store::open_in_memory().expect("in memory");
        let key = key("example.test", "master");

        store.set_confirm_writes(&key, true).expect("first");
        store.set_confirm_writes(&key, false).expect("second");
        store.set_confirm_writes(&key, true).expect("third");

        assert_eq!(store.confirm_writes(&key).expect("last"), Some(true));
        assert_eq!(all_settings(&store), ["example.test/master=1"]);
    }

    // Keyed on the server alone, or on the database name alone, one row serves two databases.
    #[test]
    fn confirm_writes_of_two_databases_on_one_server_are_independent() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .set_confirm_writes(&key("example.test", "master"), true)
            .expect("master on");
        store
            .set_confirm_writes(&key("example.test", "model"), false)
            .expect("model off");

        assert_eq!(
            store
                .confirm_writes(&key("example.test", "master"))
                .expect("master"),
            Some(true)
        );
        assert_eq!(
            store
                .confirm_writes(&key("example.test", "model"))
                .expect("model"),
            Some(false)
        );
        assert_eq!(
            store
                .confirm_writes(&key("example.test", "tempdb"))
                .expect("tempdb"),
            None,
            "a third database of the same server keeps its own, unset setting"
        );
    }

    // Keyed on the database name without the server, a setting on one server answers for the same
    // database name on another.
    #[test]
    fn confirm_writes_of_one_database_name_on_two_servers_are_independent() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .set_confirm_writes(&key("example.test", "master"), true)
            .expect("our server on");

        assert_eq!(
            store
                .confirm_writes(&key("other.example.test", "master"))
                .expect("the other server"),
            None
        );
        store
            .set_confirm_writes(&key("other.example.test", "master"), false)
            .expect("the other server off");
        assert_eq!(
            store
                .confirm_writes(&key("example.test", "master"))
                .expect("our server"),
            Some(true),
            "the other server's setting did not overwrite ours"
        );
        assert_eq!(
            all_settings(&store),
            ["example.test/master=1", "other.example.test/master=0"]
        );
    }

    // A panel folded before a restart comes back open, or folding one panel folds the other.
    #[test]
    fn folded_panels_are_stored_apart_and_default_to_open() {
        let store = Store::open_in_memory().expect("in memory");
        assert!(!store.panel_collapsed("connections").expect("never set"));

        store
            .set_panel_collapsed("connections", true)
            .expect("fold");
        store
            .set_panel_collapsed("connections", true)
            .expect("fold again");

        assert!(store.panel_collapsed("connections").expect("folded"));
        assert!(!store.panel_collapsed("side").expect("other panel"));
        store
            .set_panel_collapsed("connections", false)
            .expect("open");
        assert!(!store.panel_collapsed("connections").expect("open"));
    }
}
