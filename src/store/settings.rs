//! The stored confirm-before-write setting of a database of a profile and the folded state of the side panels.

use rusqlite::{OptionalExtension, params};

use crate::store::db::{Store, StoreError};

/// The `db_settings` profile id that marks a row as a panel's, not a database's; stored ids start at 1.
const PANEL_ROWS: i64 = 0;

impl Store {
    /// Whether the panel `name` was left folded away; false = never folded.
    pub fn panel_collapsed(&self, name: &str) -> Result<bool, StoreError> {
        Ok(self.setting(PANEL_ROWS, name)?.unwrap_or(false))
    }

    /// Stores whether the panel `name` is folded away.
    pub fn set_panel_collapsed(&self, name: &str, collapsed: bool) -> Result<(), StoreError> {
        self.set_confirm_writes(PANEL_ROWS, name, collapsed)
    }

    /// The stored confirm-before-write setting of `database` of profile `profile_id`; None = never set.
    pub fn confirm_writes(
        &self,
        profile_id: i64,
        database: &str,
    ) -> Result<Option<bool>, StoreError> {
        self.setting(profile_id, database)
    }

    /// Stores whether writes to `database` of profile `profile_id` are confirmed before they run.
    pub fn set_confirm_writes(
        &self,
        profile_id: i64,
        database: &str,
        on: bool,
    ) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO db_settings (profile_id, \"database\", confirm_writes) \
             VALUES (?, ?, ?) \
             ON CONFLICT (profile_id, \"database\") DO UPDATE SET \
             confirm_writes = excluded.confirm_writes",
            params![profile_id, database, on],
        )?;
        Ok(())
    }

    /// The row of `name` under `owner`; SQL Server names its databases case-insensitively.
    fn setting(&self, owner: i64, name: &str) -> Result<Option<bool>, StoreError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT confirm_writes FROM db_settings \
                 WHERE profile_id = ? AND \"database\" = ? COLLATE NOCASE",
                params![owner, name],
                |row| row.get::<_, bool>(0),
            )
            .optional()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every setting in the store, whatever the queries below filter on.
    fn all_settings(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare(
                "SELECT profile_id || '/' || \"database\" || '=' || confirm_writes \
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

        assert_eq!(store.confirm_writes(1, "master").expect("never set"), None);

        store.set_confirm_writes(1, "master", true).expect("on");
        assert_eq!(store.confirm_writes(1, "master").expect("on"), Some(true));

        store.set_confirm_writes(1, "master", false).expect("off");
        assert_eq!(store.confirm_writes(1, "master").expect("off"), Some(false));
        assert_eq!(all_settings(&store), ["1/master=0"]);
    }

    // A plain INSERT turns the second change of the same database into a UNIQUE violation the UI shows as a failure.
    #[test]
    fn setting_confirm_writes_twice_keeps_one_row_with_the_last_value() {
        let store = Store::open_in_memory().expect("in memory");

        store.set_confirm_writes(1, "master", true).expect("first");
        store
            .set_confirm_writes(1, "master", false)
            .expect("second");
        store.set_confirm_writes(1, "master", true).expect("third");

        assert_eq!(store.confirm_writes(1, "master").expect("last"), Some(true));
        assert_eq!(all_settings(&store), ["1/master=1"]);
    }

    // Keyed on the profile alone, or on the database name alone, one row serves two databases;
    // keyed on the server name, a dev and a prod container behind one ServerName share a row.
    #[test]
    fn confirm_writes_of_two_profiles_and_two_databases_are_independent() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .set_confirm_writes(1, "master", true)
            .expect("dev master on");
        store
            .set_confirm_writes(1, "model", false)
            .expect("dev model off");
        store
            .set_confirm_writes(2, "master", false)
            .expect("prod master off");

        assert_eq!(store.confirm_writes(1, "master").expect("dev"), Some(true));
        assert_eq!(store.confirm_writes(1, "model").expect("dev"), Some(false));
        assert_eq!(
            store.confirm_writes(2, "master").expect("prod"),
            Some(false)
        );
        assert_eq!(store.confirm_writes(2, "model").expect("prod"), None);
        assert_eq!(store.confirm_writes(1, "tempdb").expect("dev"), None);
    }

    // A case-sensitive lookup lets `USE PROD` slip past the setting stored for `prod`.
    #[test]
    fn confirm_writes_finds_a_database_whatever_its_case() {
        let store = Store::open_in_memory().expect("in memory");

        store.set_confirm_writes(1, "prod", true).expect("on");

        assert_eq!(store.confirm_writes(1, "PROD").expect("upper"), Some(true));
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
