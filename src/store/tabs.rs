//! The editor tabs that were open when the app last closed.

use rusqlite::{Row, params};

use crate::store::db::{Store, StoreError};

/// One saved editor tab: what it was called, the SQL typed in it and the profile it belonged to.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedTab {
    /// Name of the tab as the editor shows it.
    pub title: String,
    /// The SQL that was in the tab.
    pub sql: String,
    /// Profile the tab was open on, None for a tab without a connection.
    pub profile_id: Option<i64>,
}

impl Store {
    /// The saved editor tabs, in the order they were open.
    pub fn tabs(&self) -> Result<Vec<SavedTab>, StoreError> {
        let mut statement = self
            .conn()
            .prepare("SELECT title, sql, profile_id FROM tabs ORDER BY position")?;
        let tabs = statement
            .query_map([], row_to_tab)?
            .collect::<Result<Vec<SavedTab>, rusqlite::Error>>()?;
        Ok(tabs)
    }

    /// Replaces every saved tab with `tabs` in one transaction, numbered 0..n in the given
    /// order; an empty list leaves no saved tab.
    pub fn save_tabs(&self, tabs: &[SavedTab]) -> Result<(), StoreError> {
        let transaction = self.conn().unchecked_transaction()?;
        transaction.execute("DELETE FROM tabs", [])?;
        for (position, tab) in (0_i64..).zip(tabs) {
            transaction.execute(
                "INSERT INTO tabs (position, title, sql, profile_id) VALUES (?, ?, ?, ?)",
                params![position, tab.title, tab.sql, tab.profile_id],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }
}

/// One saved tab, however it was selected.
fn row_to_tab(row: &Row<'_>) -> rusqlite::Result<SavedTab> {
    Ok(SavedTab {
        title: row.get(0)?,
        sql: row.get(1)?,
        profile_id: row.get(2)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(title: &str, sql: &str) -> SavedTab {
        SavedTab {
            title: title.into(),
            sql: sql.into(),
            profile_id: None,
        }
    }

    /// Every row the tabs table holds, as "position:title/sql", whatever the queries below read.
    fn rows(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare("SELECT position || ':' || title || '/' || sql FROM tabs ORDER BY position")
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("saved tabs")
    }

    // Saving on top of what is already there brings back tabs the user closed before restarting.
    #[test]
    fn save_tabs_replaces_the_tabs_saved_before() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .save_tabs(&[tab("first", "SELECT 1"), tab("second", "SELECT 2")])
            .expect("first save");
        store
            .save_tabs(&[tab("third", "SELECT 3")])
            .expect("second save");

        assert_eq!(rows(&store), ["0:third/SELECT 3"]);
        assert_eq!(store.tabs().expect("tabs"), [tab("third", "SELECT 3")]);
    }

    // Positions taken from the editor's own counters, or counting from 1, leave gaps and a row
    // the next save overwrites with a different tab.
    #[test]
    fn save_tabs_numbers_its_rows_from_zero_in_the_given_order() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .save_tabs(&[
                tab("one", "SELECT 1"),
                tab("two", "SELECT 2"),
                tab("three", "SELECT 3"),
            ])
            .expect("save");

        assert_eq!(
            rows(&store),
            ["0:one/SELECT 1", "1:two/SELECT 2", "2:three/SELECT 3"]
        );
    }

    // Ordered by title, or by the order the rows were written, the tabs reopen in another order
    // than the user left them.
    #[test]
    fn tabs_returns_the_saved_tabs_by_position() {
        let store = Store::open_in_memory().expect("in memory");
        for (position, title) in [(2, "alpha"), (1, "mike"), (0, "zulu")] {
            store
                .conn()
                .execute(
                    "INSERT INTO tabs (position, title, sql) VALUES (?, ?, 'SELECT 1')",
                    params![position, title],
                )
                .expect("row");
        }

        assert_eq!(
            store.tabs().expect("tabs"),
            [
                tab("zulu", "SELECT 1"),
                tab("mike", "SELECT 1"),
                tab("alpha", "SELECT 1"),
            ]
        );
    }

    // An empty list treated as nothing to save keeps the tabs the user closed on purpose.
    #[test]
    fn saving_an_empty_list_clears_the_saved_tabs() {
        let store = Store::open_in_memory().expect("in memory");
        store
            .save_tabs(&[tab("first", "SELECT 1")])
            .expect("save a tab");

        store.save_tabs(&[]).expect("save no tabs");

        assert!(store.tabs().expect("tabs").is_empty());
        assert!(rows(&store).is_empty());
    }

    // A profile_id left out of the INSERT or the SELECT silently forgets which connection a tab
    // was open on: it reopens as a tab with no connection.
    #[test]
    fn save_tabs_keeps_the_profile_of_every_tab() {
        let store = Store::open_in_memory().expect("in memory");

        store
            .save_tabs(&[
                SavedTab {
                    title: "bound".into(),
                    sql: "SELECT 1".into(),
                    profile_id: Some(7),
                },
                tab("unbound", "SELECT 2"),
            ])
            .expect("save");

        assert_eq!(
            store
                .tabs()
                .expect("tabs")
                .iter()
                .map(|tab| (tab.title.as_str(), tab.profile_id))
                .collect::<Vec<_>>(),
            [("bound", Some(7)), ("unbound", None)]
        );
    }

    // A save that already deleted the old tabs and then fails on one of its own rows leaves the
    // user with neither the tabs they had saved nor the ones they were closing.
    #[test]
    fn a_save_that_fails_halfway_leaves_the_tabs_saved_before_it() {
        let store = Store::open_in_memory().expect("in memory");
        store
            .save_tabs(&[tab("kept", "SELECT 0")])
            .expect("save a tab");
        store
            .conn()
            .execute_batch(
                "CREATE TRIGGER refuse_bad_tab BEFORE INSERT ON tabs WHEN NEW.title = 'bad' \
                 BEGIN SELECT RAISE(ABORT, 'no tab called bad'); END;",
            )
            .expect("trigger");

        let error = store
            .save_tabs(&[tab("ok", "SELECT 1"), tab("bad", "SELECT 2")])
            .expect_err("the trigger refuses the second tab");

        assert!(error.to_string().contains("no tab called bad"), "{error}");
        assert_eq!(rows(&store), ["0:kept/SELECT 0"]);
        assert_eq!(store.tabs().expect("tabs"), [tab("kept", "SELECT 0")]);
    }
}
