//! The stored confirm-before-write setting of a database of a profile and the folded state of the side panels.

use std::collections::BTreeMap;

use rusqlite::{OptionalExtension, params};

use crate::engine::Kind;
use crate::store::db::{Store, StoreError};

/// The `app_settings` name of the user's snippets.
const SNIPPETS_SETTING: &str = "snippets";

/// Rows a run reads before it pauses when the user never set a limit.
pub const DEFAULT_ROW_LIMIT: u64 = 100_000;

/// The `app_settings` name of the row limit.
const ROW_LIMIT_SETTING: &str = "row_limit";

/// The `app_settings` name of the credential store choice.
const SECRET_STORE_SETTING: &str = "secret_store";

/// The `app_settings` name of how the object tree shows the kinds of a schema.
const TREE_VIEW_SETTING: &str = "tree_view";

/// How every object tree in the app shows the kinds of object a schema holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeView {
    /// One row of kind chips above the schemas of a database; a schema opens into one list of the
    /// kinds the chips light.
    #[default]
    Grouped,
    /// Kind chips with counts on every schema row; the schema lists the kinds lit on its own row.
    Filtered,
}

impl TreeView {
    /// Every choice, in the order the `View options` menu lists them.
    pub const ALL: [TreeView; 2] = [TreeView::Grouped, TreeView::Filtered];

    /// The stored text: "grouped" | "filtered".
    pub fn label(self) -> &'static str {
        match self {
            Self::Grouped => "grouped",
            Self::Filtered => "filtered",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.label() == label)
    }
}

/// Where profile passwords are kept, as the user chose in the welcome dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretStore {
    /// The OS keychain: macOS Keychain, Windows Credential Manager, Linux Secret Service.
    Os,
    /// The Osprey vault file, sealed with a master password.
    Vault,
    /// Memory only: every password is asked once per app session.
    Session,
}

impl SecretStore {
    /// Every choice, in the order the welcome dialog lists them.
    pub const ALL: [SecretStore; 3] = [SecretStore::Os, SecretStore::Vault, SecretStore::Session];

    /// The stored text: "os", "vault", "session".
    pub fn label(self) -> &'static str {
        match self {
            Self::Os => "os",
            Self::Vault => "vault",
            Self::Session => "session",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|store| store.label() == label)
    }
}

/// A template the editor expands when its abbreviation is typed and Tab is pressed.
///
/// `$1`..`$9` in the template are tab stops visited in that order, `$0` is the last one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snippet {
    /// The engine whose editors offer it.
    pub engine: Kind,
    /// The word that expands, matched case-insensitively.
    pub abbreviation: String,
    /// The text that replaces the abbreviation.
    pub template: String,
}

/// The `db_settings` profile id that marks a row as a panel's, not a database's; stored ids start at 1.
const PANEL_ROWS: i64 = 0;

impl Store {
    /// Whether the panel `name` was left folded away; false = never folded.
    pub fn panel_collapsed(&self, name: &str) -> Result<bool, StoreError> {
        Ok(self.confirm_writes(PANEL_ROWS, name)?.unwrap_or(false))
    }

    /// Stores whether the panel `name` is folded away.
    pub fn set_panel_collapsed(&self, name: &str, collapsed: bool) -> Result<(), StoreError> {
        self.set_confirm_writes(PANEL_ROWS, name, collapsed)
    }

    /// Rows a run reads before it pauses; 0 = no limit, [`DEFAULT_ROW_LIMIT`] when never set.
    pub fn row_limit(&self) -> Result<u64, StoreError> {
        let stored = self
            .conn()
            .query_row(
                "SELECT value FROM app_settings WHERE name = ?",
                [ROW_LIMIT_SETTING],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(stored
            .and_then(|text| text.parse().ok())
            .unwrap_or(DEFAULT_ROW_LIMIT))
    }

    /// Stores how many rows a run reads before it pauses; 0 = no limit.
    pub fn set_row_limit(&self, rows: u64) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO app_settings (name, value) VALUES (?, ?) \
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![ROW_LIMIT_SETTING, rows.to_string()],
        )?;
        Ok(())
    }

    /// Where passwords are kept; None until the user chose, or when the stored text is unknown.
    pub fn secret_store(&self) -> Result<Option<SecretStore>, StoreError> {
        let stored = self
            .conn()
            .query_row(
                "SELECT value FROM app_settings WHERE name = ?",
                [SECRET_STORE_SETTING],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(stored.as_deref().and_then(SecretStore::parse))
    }

    /// Stores where passwords are kept.
    pub fn set_secret_store(&self, store: SecretStore) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO app_settings (name, value) VALUES (?, ?) \
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![SECRET_STORE_SETTING, store.label()],
        )?;
        Ok(())
    }

    /// How the object tree shows kinds; [`TreeView::default`] when the user never chose or when the
    /// stored text names a view this build does not know.
    pub fn tree_view(&self) -> Result<TreeView, StoreError> {
        let stored = self
            .conn()
            .query_row(
                "SELECT value FROM app_settings WHERE name = ?",
                [TREE_VIEW_SETTING],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(stored
            .as_deref()
            .and_then(TreeView::parse)
            .unwrap_or_default())
    }

    /// Stores how the object tree shows kinds.
    pub fn set_tree_view(&self, view: TreeView) -> Result<(), StoreError> {
        self.conn().execute(
            "INSERT INTO app_settings (name, value) VALUES (?, ?) \
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![TREE_VIEW_SETTING, view.label()],
        )?;
        Ok(())
    }

    /// The snippets the user wrote, in the order they were saved; none if none were saved or the
    /// stored text is unreadable.
    pub fn snippets(&self) -> Result<Vec<Snippet>, StoreError> {
        let stored = self
            .conn()
            .query_row(
                "SELECT value FROM app_settings WHERE name = ?",
                [SNIPPETS_SETTING],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        let Some(serde_json::Value::Array(items)) =
            stored.and_then(|text| serde_json::from_str(&text).ok())
        else {
            return Ok(Vec::new());
        };
        let text = |item: &serde_json::Value, field: &str| {
            item.get(field)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        Ok(items
            .iter()
            .filter_map(|item| {
                Some(Snippet {
                    engine: Kind::parse(&text(item, "engine")?)?,
                    abbreviation: text(item, "abbreviation")?,
                    template: text(item, "template")?,
                })
            })
            .collect())
    }

    /// Stores `snippets` as the user's list, replacing the one stored before.
    pub fn set_snippets(&self, snippets: &[Snippet]) -> Result<(), StoreError> {
        let items: Vec<serde_json::Value> = snippets
            .iter()
            .map(|snippet| {
                serde_json::json!({
                    "engine": snippet.engine.label(),
                    "abbreviation": snippet.abbreviation,
                    "template": snippet.template,
                })
            })
            .collect();
        self.conn().execute(
            "INSERT INTO app_settings (name, value) VALUES (?, ?) \
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![
                SNIPPETS_SETTING,
                serde_json::Value::Array(items).to_string()
            ],
        )?;
        Ok(())
    }

    /// The stored confirm-before-write setting of `database` of profile `profile_id`; None = never
    /// set. SQL Server names its databases case-insensitively, so does this lookup.
    pub fn confirm_writes(
        &self,
        profile_id: i64,
        database: &str,
    ) -> Result<Option<bool>, StoreError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT confirm_writes FROM db_settings \
                 WHERE profile_id = ? AND \"database\" = ? COLLATE NOCASE",
                params![profile_id, database],
                |row| row.get::<_, bool>(0),
            )
            .optional()?)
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

    /// Every stored confirm-before-write setting of profile `profile_id`, by database.
    pub(crate) fn confirm_writes_of(
        &self,
        profile_id: i64,
    ) -> Result<BTreeMap<String, bool>, StoreError> {
        let mut statement = self
            .conn()
            .prepare("SELECT \"database\", confirm_writes FROM db_settings WHERE profile_id = ?")?;
        let rows = statement.query_map([profile_id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<BTreeMap<String, bool>, rusqlite::Error>>()?)
    }

    /// Removes every confirm-before-write setting of profile `profile_id`.
    pub(crate) fn clear_confirm_writes(&self, profile_id: i64) -> Result<(), StoreError> {
        self.conn().execute(
            "DELETE FROM db_settings WHERE profile_id = ?",
            params![profile_id],
        )?;
        Ok(())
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

    // a view that reads back as the other one draws the tree the user did not pick, and a value a
    // newer build wrote for a view this one does not know would leave the tree with no view at all.
    #[test]
    fn the_tree_view_round_trips_and_a_missing_or_unknown_value_reads_grouped() {
        let store = Store::open_in_memory().expect("in memory");
        assert_eq!(store.tree_view().expect("never set"), TreeView::Grouped);

        store.set_tree_view(TreeView::Filtered).expect("filtered");
        assert_eq!(store.tree_view().expect("filtered"), TreeView::Filtered);
        store.set_tree_view(TreeView::Grouped).expect("grouped");
        assert_eq!(store.tree_view().expect("grouped"), TreeView::Grouped);

        // a second choice overwrites the row instead of failing on it
        assert_eq!(
            store
                .conn()
                .query_row(
                    "SELECT count(*) FROM app_settings WHERE name = 'tree_view'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .expect("one row"),
            1
        );

        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'columns' WHERE name = 'tree_view'",
                [],
            )
            .expect("unknown text");
        assert_eq!(store.tree_view().expect("unknown"), TreeView::Grouped);
    }

    // A choice that does not read back, or a never-made choice that reads as one, shows the welcome
    // dialog every start or never.
    #[test]
    fn the_secret_store_reads_none_until_chosen_and_then_the_last_choice() {
        let store = Store::open_in_memory().expect("in memory");
        assert_eq!(store.secret_store().expect("unset"), None);

        store.set_secret_store(SecretStore::Vault).expect("vault");
        store
            .set_secret_store(SecretStore::Session)
            .expect("session");

        assert_eq!(
            store.secret_store().expect("set"),
            Some(SecretStore::Session)
        );

        // a choice written by a later build reads as no choice, so the dialog asks again
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'cloud' WHERE name = 'secret_store'",
                [],
            )
            .expect("unknown text");
        assert_eq!(store.secret_store().expect("unknown"), None);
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

    // A snippet that is lost on reopen is no snippet: the file store must hand back what was saved,
    // newlines and quotes included, and a later save must replace the list, not add to it.
    #[test]
    fn snippets_survive_a_reopen_and_a_save_replaces_the_list() {
        let dir = std::env::temp_dir().join(format!("osprey-snippets-{}", std::process::id()));
        let path = dir.join("store.sqlite3");
        let first = Snippet {
            engine: Kind::Mssql,
            abbreviation: "sel1".to_owned(),
            template: "SELECT '$1'\nFROM $0".to_owned(),
        };
        let second = Snippet {
            engine: Kind::Redis,
            abbreviation: "scan".to_owned(),
            template: "SCAN 0".to_owned(),
        };
        {
            let store = Store::open(&path).expect("open");
            assert_eq!(store.snippets().expect("none yet"), []);
            store
                .set_snippets(&[first.clone(), second.clone()])
                .expect("save two");
            store
                .set_snippets(std::slice::from_ref(&second))
                .expect("save one");
        }

        let reopened = Store::open(&path).expect("reopen");
        assert_eq!(reopened.snippets().expect("read"), [second]);
        drop(reopened);
        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    // A corrupt value, or one bad entry, must not stop the editors from loading the good snippets.
    #[test]
    fn unreadable_snippet_text_and_bad_entries_are_dropped_not_fatal() {
        let store = Store::open_in_memory().expect("in memory");
        let put = |value: &str| {
            store
                .conn()
                .execute(
                    "INSERT INTO app_settings (name, value) VALUES ('snippets', ?) \
                     ON CONFLICT (name) DO UPDATE SET value = excluded.value",
                    [value],
                )
                .expect("put");
        };

        put("not json");
        assert_eq!(store.snippets().expect("garbage"), []);
        put("{\"engine\": \"mssql\"}");
        assert_eq!(store.snippets().expect("not a list"), []);
        put(r#"[{"engine":"oracle","abbreviation":"a","template":"b"},
                {"engine":"mssql","abbreviation":"a"},
                {"engine":"redis","abbreviation":"ok","template":"PING"}]"#);
        assert_eq!(
            store.snippets().expect("mixed"),
            [Snippet {
                engine: Kind::Redis,
                abbreviation: "ok".to_owned(),
                template: "PING".to_owned(),
            }]
        );
    }

    // A limit that comes back as the default after a restart, or a 0 read as "unset", pauses a run
    // the user made unlimited.
    #[test]
    fn the_row_limit_survives_a_reopen_and_zero_stays_zero() {
        let dir = std::env::temp_dir().join(format!("osprey-row-limit-{}", std::process::id()));
        let path = dir.join("store.sqlite3");
        {
            let store = Store::open(&path).expect("open");
            assert_eq!(store.row_limit().expect("never set"), DEFAULT_ROW_LIMIT);
            store.set_row_limit(250).expect("set");
            store.set_row_limit(0).expect("set again");
            store.set_row_limit(250).expect("and again");
        }
        let reopened = Store::open(&path).expect("reopen");
        assert_eq!(reopened.row_limit().expect("read"), 250);
        reopened.set_row_limit(0).expect("unlimited");
        drop(reopened);

        let again = Store::open(&path).expect("reopen");
        assert_eq!(again.row_limit().expect("read"), 0);
        drop(again);
        std::fs::remove_dir_all(&dir).expect("clean up");
    }
}
