//! What the app keeps for itself in `app_settings`: the preferences the Preferences menu sets, the
//! row limit, the credential store, the snippets, and the confirm-before-write setting of a
//! database of a profile.

use std::collections::BTreeMap;

use rusqlite::{OptionalExtension, params};

use crate::engine::Kind;
use crate::model::format::{CellFormat, DateFormat, NullDisplay, NumberFormat};
use crate::store::db::{Store, StoreError};

/// The `app_settings` name of the user's snippets.
const SNIPPETS_SETTING: &str = "snippets";

/// Rows a run reads before it pauses when the user never set a limit.
pub const DEFAULT_ROW_LIMIT: u64 = 100_000;

/// The `app_settings` name of the row limit.
const ROW_LIMIT_SETTING: &str = "row_limit";

/// Rows at which a table-tab sort or filter that cannot use an index asks before it runs, when the
/// user never set a threshold.
pub const DEFAULT_SLOW_ROWS: u64 = 1_000_000;

/// The `app_settings` name of the row count the slow query guard asks at.
const SLOW_ROWS_SETTING: &str = "slow_rows";

/// The `app_settings` name of the credential store choice.
const SECRET_STORE_SETTING: &str = "secret_store";

/// The `app_settings` name of how the object tree shows the kinds of a schema.
const TREE_VIEW_SETTING: &str = "tree_view";

/// The `app_settings` name of the pinned path above the object tree.
const STICKY_PATH_SETTING: &str = "sticky_path";

/// The `app_settings` name of the row counts in the object tree.
const ROW_COUNTS_SETTING: &str = "row_counts";

/// The `app_settings` name of the `Recent` branch of the object tree.
const RECENT_SETTING: &str = "recent";

/// The `app_settings` name of the text size of the app.
const TEXT_SIZE_SETTING: &str = "text_size";

/// The `app_settings` name of how the grid spells a number.
const NUMBERS_SETTING: &str = "numbers";

/// The `app_settings` name of how the grid spells a date.
const DATES_SETTING: &str = "dates";

/// The `app_settings` name of what the grid draws for a NULL cell.
const NULL_SETTING: &str = "null";

/// The `app_settings` name of the size of the editor's text.
const EDITOR_FONT_SIZE_SETTING: &str = "editor_font_size";

/// The `app_settings` name of the editor's line numbers.
const LINE_NUMBERS_SETTING: &str = "line_numbers";

/// The `app_settings` name of the editor wrapping a line longer than itself.
const WRAP_LINES_SETTING: &str = "wrap_lines";

/// The `app_settings` name of what Tab inserts in the editor.
const TAB_WIDTH_SETTING: &str = "tab_width";

/// The `app_settings` name of bringing back the connections the app had when it last closed.
const RECONNECT_AT_START_SETTING: &str = "reconnect_at_start";

/// The `app_settings` name of the profiles whose connections the app had open when it last closed.
const OPEN_PROFILES_SETTING: &str = "open_profiles";

/// The `app_settings` name of the width of the value pane beside the grid.
const VALUE_PANE_WIDTH_SETTING: &str = "value_pane_width";

/// Width of the value pane before the user ever dragged it.
pub const DEFAULT_VALUE_PANE_WIDTH: f32 = 320.0;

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

    /// The menu entry that picks this view, in the `View options` of a tree row and in the
    /// Preferences menu.
    pub fn entry(self) -> &'static str {
        match self {
            Self::Grouped => "Grouped view",
            Self::Filtered => "Filtered view",
        }
    }
}

/// How large the text of the app is, one of three presets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextSize {
    /// 12 px text, tighter spacing and a smaller indent.
    Compact,
    /// egui's own 13 px text at the app's spacing.
    #[default]
    Normal,
    /// 15 px text at the app's spacing.
    Big,
}

impl TextSize {
    /// Every choice, in the order the Preferences menu lists them.
    pub const ALL: [TextSize; 3] = [TextSize::Compact, TextSize::Normal, TextSize::Big];

    /// The stored text: "compact" | "normal" | "big".
    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Normal => "normal",
            Self::Big => "big",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|size| size.label() == label)
    }

    /// The menu entry that picks this size.
    pub fn entry(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Normal => "Normal",
            Self::Big => "Big",
        }
    }
}

/// How large the text of the SQL editor is, on a scale of its own beside [`TextSize`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditorFontSize {
    /// egui's own 13 px monospace text.
    #[default]
    Normal,
    /// 11 px, for a buffer that has to hold a lot of lines.
    Small,
    /// 16 px, for a buffer read from a distance.
    Big,
}

impl EditorFontSize {
    /// Every choice, in the order the Preferences menu lists them.
    pub const ALL: [EditorFontSize; 3] = [
        EditorFontSize::Normal,
        EditorFontSize::Small,
        EditorFontSize::Big,
    ];

    /// The stored text: "normal" | "small" | "big".
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Small => "small",
            Self::Big => "big",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|size| size.label() == label)
    }

    /// The menu entry that picks this size.
    pub fn entry(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Small => "Small",
            Self::Big => "Big",
        }
    }

    /// The editor's monospace text, in points.
    pub fn points(self) -> f32 {
        match self {
            Self::Normal => 13.0,
            Self::Small => 11.0,
            Self::Big => 16.0,
        }
    }
}

/// How many spaces Tab inserts in the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabWidth {
    /// Four spaces, the indent T-SQL is usually written with.
    #[default]
    Four,
    /// Two spaces.
    Two,
    /// Eight spaces.
    Eight,
}

impl TabWidth {
    /// Every choice, in the order the Preferences menu lists them.
    pub const ALL: [TabWidth; 3] = [TabWidth::Four, TabWidth::Two, TabWidth::Eight];

    /// The stored text: "4" | "2" | "8".
    pub fn label(self) -> &'static str {
        match self {
            Self::Four => "4",
            Self::Two => "2",
            Self::Eight => "8",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|width| width.label() == label)
    }

    /// The menu entry that picks this width.
    pub fn entry(self) -> &'static str {
        self.label()
    }

    /// The spaces one Tab inserts.
    pub fn spaces(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Four => 4,
            Self::Eight => 8,
        }
    }
}

/// How the SQL editor draws and indents its buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorPrefs {
    /// How large the editor's text is.
    pub font_size: EditorFontSize,
    /// Whether the editor paints the number of every line beside its buffer.
    pub line_numbers: bool,
    /// Whether a line longer than the editor is wrapped, instead of running on to the right.
    pub wrap: bool,
    /// How many spaces Tab inserts.
    pub tab_width: TabWidth,
}

impl Default for EditorPrefs {
    /// The editor before the user set anything: egui's own text size, numbers beside the lines,
    /// long lines running off to the right, and Tab four spaces wide.
    fn default() -> Self {
        Self {
            font_size: EditorFontSize::Normal,
            line_numbers: true,
            wrap: false,
            tab_width: TabWidth::Four,
        }
    }
}

/// Everything the Preferences menu sets, as the app holds it and the store keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    /// How every object tree in the app shows the kinds of a schema.
    pub tree_view: TreeView,
    /// Whether the path of the header the tree scrolled past stays pinned at the top of the panel.
    pub sticky_path: bool,
    /// Whether a table row says how many rows its table holds.
    pub row_counts: bool,
    /// Whether the objects opened last get a `Recent` branch of their own.
    pub recent: bool,
    /// How large the text of the app is.
    pub text_size: TextSize,
    /// How the grid and the plain copy spell a number.
    pub numbers: NumberFormat,
    /// How the grid and the plain copy spell a date.
    pub dates: DateFormat,
    /// What the grid draws for a NULL cell.
    pub null: NullDisplay,
    /// How every SQL editor draws and indents its buffer.
    pub editor: EditorPrefs,
    /// Whether the app opens the connections it had open when it last closed.
    pub reconnect_at_start: bool,
}

impl Default for Preferences {
    /// The app before the user set anything: the grouped view, everything the tree has on, and
    /// egui's own text size.
    fn default() -> Self {
        Self {
            tree_view: TreeView::Grouped,
            sticky_path: true,
            row_counts: true,
            recent: true,
            text_size: TextSize::Normal,
            numbers: NumberFormat::Plain,
            dates: DateFormat::Iso,
            null: NullDisplay::Null,
            editor: EditorPrefs::default(),
            reconnect_at_start: true,
        }
    }
}

impl Preferences {
    /// How the grid and the plain copy show a cell, out of the grid choices of these preferences.
    pub fn cell_format(&self) -> CellFormat {
        CellFormat {
            numbers: self.numbers,
            dates: self.dates,
            null: self.null,
        }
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

    /// Width of the value pane in points: the one the user dragged it to, or
    /// [`DEFAULT_VALUE_PANE_WIDTH`] while nobody dragged it, or when the stored text is no width.
    pub fn value_pane_width(&self) -> Result<f32, StoreError> {
        Ok(setting(self.conn(), VALUE_PANE_WIDTH_SETTING)?
            .and_then(|text| text.parse().ok())
            .filter(|width: &f32| width.is_finite() && *width > 0.0)
            .unwrap_or(DEFAULT_VALUE_PANE_WIDTH))
    }

    /// Stores the width the user dragged the value pane to, for the next start; a width narrower
    /// than the pane can be drawn at is stored as the narrowest it takes.
    pub fn set_value_pane_width(&self, width: f32) -> Result<(), StoreError> {
        put_setting(
            self.conn(),
            VALUE_PANE_WIDTH_SETTING,
            &width.max(1.0).to_string(),
        )
    }

    /// Every preference of the Preferences menu; one the user never set, or a text this build does
    /// not know, reads its default.
    pub fn preferences(&self) -> Result<Preferences, StoreError> {
        Ok(Preferences {
            tree_view: self.tree_view()?,
            sticky_path: flag(self.conn(), STICKY_PATH_SETTING, true)?,
            row_counts: flag(self.conn(), ROW_COUNTS_SETTING, true)?,
            recent: flag(self.conn(), RECENT_SETTING, true)?,
            text_size: setting(self.conn(), TEXT_SIZE_SETTING)?
                .as_deref()
                .and_then(TextSize::parse)
                .unwrap_or_default(),
            numbers: setting(self.conn(), NUMBERS_SETTING)?
                .as_deref()
                .and_then(NumberFormat::parse)
                .unwrap_or_default(),
            dates: setting(self.conn(), DATES_SETTING)?
                .as_deref()
                .and_then(DateFormat::parse)
                .unwrap_or_default(),
            null: setting(self.conn(), NULL_SETTING)?
                .as_deref()
                .and_then(NullDisplay::parse)
                .unwrap_or_default(),
            editor: EditorPrefs {
                font_size: setting(self.conn(), EDITOR_FONT_SIZE_SETTING)?
                    .as_deref()
                    .and_then(EditorFontSize::parse)
                    .unwrap_or_default(),
                line_numbers: flag(self.conn(), LINE_NUMBERS_SETTING, true)?,
                wrap: flag(self.conn(), WRAP_LINES_SETTING, false)?,
                tab_width: setting(self.conn(), TAB_WIDTH_SETTING)?
                    .as_deref()
                    .and_then(TabWidth::parse)
                    .unwrap_or_default(),
            },
            reconnect_at_start: flag(self.conn(), RECONNECT_AT_START_SETTING, true)?,
        })
    }

    /// Stores every preference under the names the app reads them back from, in one transaction, so
    /// the next start either sees the whole choice or none of it.
    pub fn set_preferences(&self, preferences: &Preferences) -> Result<(), StoreError> {
        let transaction = self.conn().unchecked_transaction()?;
        // the transaction as the plain connection the setting helpers work on
        let conn: &rusqlite::Connection = &transaction;
        put_setting(conn, TREE_VIEW_SETTING, preferences.tree_view.label())?;
        put_setting(conn, STICKY_PATH_SETTING, on_off(preferences.sticky_path))?;
        put_setting(conn, ROW_COUNTS_SETTING, on_off(preferences.row_counts))?;
        put_setting(conn, RECENT_SETTING, on_off(preferences.recent))?;
        put_setting(conn, TEXT_SIZE_SETTING, preferences.text_size.label())?;
        put_setting(conn, NUMBERS_SETTING, preferences.numbers.label())?;
        put_setting(conn, DATES_SETTING, preferences.dates.label())?;
        put_setting(conn, NULL_SETTING, preferences.null.label())?;
        put_setting(
            conn,
            EDITOR_FONT_SIZE_SETTING,
            preferences.editor.font_size.label(),
        )?;
        put_setting(
            conn,
            LINE_NUMBERS_SETTING,
            on_off(preferences.editor.line_numbers),
        )?;
        put_setting(conn, WRAP_LINES_SETTING, on_off(preferences.editor.wrap))?;
        put_setting(
            conn,
            TAB_WIDTH_SETTING,
            preferences.editor.tab_width.label(),
        )?;
        put_setting(
            conn,
            RECONNECT_AT_START_SETTING,
            on_off(preferences.reconnect_at_start),
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Rows a run reads before it pauses; 0 = no limit, [`DEFAULT_ROW_LIMIT`] when never set.
    pub fn row_limit(&self) -> Result<u64, StoreError> {
        let stored = setting(self.conn(), ROW_LIMIT_SETTING)?;
        Ok(stored
            .and_then(|text| text.parse().ok())
            .unwrap_or(DEFAULT_ROW_LIMIT))
    }

    /// Stores how many rows a run reads before it pauses; 0 = no limit.
    pub fn set_row_limit(&self, rows: u64) -> Result<(), StoreError> {
        put_setting(self.conn(), ROW_LIMIT_SETTING, &rows.to_string())
    }

    /// Rows at which a table-tab sort or filter that cannot use an index asks before it runs; 0 =
    /// the guard is off, [`DEFAULT_SLOW_ROWS`] when never set.
    pub fn slow_rows(&self) -> Result<u64, StoreError> {
        let stored = setting(self.conn(), SLOW_ROWS_SETTING)?;
        Ok(stored
            .and_then(|text| text.parse().ok())
            .unwrap_or(DEFAULT_SLOW_ROWS))
    }

    /// Stores the row count the slow query guard asks at; 0 = off.
    pub fn set_slow_rows(&self, rows: u64) -> Result<(), StoreError> {
        put_setting(self.conn(), SLOW_ROWS_SETTING, &rows.to_string())
    }

    /// Where passwords are kept; None until the user chose, or when the stored text is unknown.
    pub fn secret_store(&self) -> Result<Option<SecretStore>, StoreError> {
        Ok(setting(self.conn(), SECRET_STORE_SETTING)?
            .as_deref()
            .and_then(SecretStore::parse))
    }

    /// Stores where passwords are kept.
    pub fn set_secret_store(&self, store: SecretStore) -> Result<(), StoreError> {
        put_setting(self.conn(), SECRET_STORE_SETTING, store.label())
    }

    /// How the object tree shows kinds; [`TreeView::default`] when the user never chose or when the
    /// stored text names a view this build does not know.
    pub fn tree_view(&self) -> Result<TreeView, StoreError> {
        Ok(setting(self.conn(), TREE_VIEW_SETTING)?
            .as_deref()
            .and_then(TreeView::parse)
            .unwrap_or_default())
    }

    /// Stores how the object tree shows kinds: the one key the `View options` of a tree row and the
    /// `Tree` submenu of the Preferences menu share.
    pub fn set_tree_view(&self, view: TreeView) -> Result<(), StoreError> {
        put_setting(self.conn(), TREE_VIEW_SETTING, view.label())
    }

    /// The profiles whose connections the app had open when it last closed, in the order it held
    /// them; none when it closed without a connection, was never closed, or wrote text this build
    /// cannot read.
    pub fn open_profiles(&self) -> Result<Vec<i64>, StoreError> {
        Ok(setting(self.conn(), OPEN_PROFILES_SETTING)?
            .unwrap_or_default()
            .split(',')
            .filter_map(|id| id.trim().parse().ok())
            .collect())
    }

    /// Stores the profiles whose connections the app has open, as the list the next start reads
    /// back; an empty list says it closed without a connection.
    pub fn set_open_profiles(&self, ids: &[i64]) -> Result<(), StoreError> {
        let list = ids
            .iter()
            .map(i64::to_string)
            .collect::<Vec<String>>()
            .join(",");
        put_setting(self.conn(), OPEN_PROFILES_SETTING, &list)
    }

    /// The snippets the user wrote, in the order they were saved; none if none were saved or the
    /// stored text is unreadable.
    pub fn snippets(&self) -> Result<Vec<Snippet>, StoreError> {
        let stored = setting(self.conn(), SNIPPETS_SETTING)?;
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
        put_setting(
            self.conn(),
            SNIPPETS_SETTING,
            &serde_json::Value::Array(items).to_string(),
        )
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

/// The `app_settings` value of `name`; None when it was never written.
fn setting(conn: &rusqlite::Connection, name: &str) -> Result<Option<String>, StoreError> {
    Ok(conn
        .query_row(
            "SELECT value FROM app_settings WHERE name = ?",
            [name],
            |row| row.get::<_, String>(0),
        )
        .optional()?)
}

/// Writes `value` as the `app_settings` value of `name`, overwriting whatever was there.
fn put_setting(conn: &rusqlite::Connection, name: &str, value: &str) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO app_settings (name, value) VALUES (?, ?) \
         ON CONFLICT (name) DO UPDATE SET value = excluded.value",
        params![name, value],
    )?;
    Ok(())
}

/// How a switch of the Preferences menu is stored: "on" | "off".
fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// The stored switch of `name`: "on" and "off" read as the switch they say, anything else, and a
/// switch never written, reads `default`.
fn flag(conn: &rusqlite::Connection, name: &str, default: bool) -> Result<bool, StoreError> {
    Ok(match setting(conn, name)?.as_deref() {
        Some("on") => true,
        Some("off") => false,
        _ => default,
    })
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

    // A preference that reads back as another one, or a Preferences menu that writes the view under
    // a key of its own, leaves the user a tree they did not pick and a choice gone at the next start.
    #[test]
    fn every_preference_round_trips_and_a_missing_or_unknown_value_reads_its_default() {
        let store = Store::open_in_memory().expect("in memory");
        assert_eq!(
            store.preferences().expect("never set"),
            Preferences {
                tree_view: TreeView::Grouped,
                sticky_path: true,
                row_counts: true,
                recent: true,
                text_size: TextSize::Normal,
                numbers: NumberFormat::Plain,
                dates: DateFormat::Iso,
                null: NullDisplay::Null,
                editor: EditorPrefs {
                    font_size: EditorFontSize::Normal,
                    line_numbers: true,
                    wrap: false,
                    tab_width: TabWidth::Four,
                },
                reconnect_at_start: true,
            }
        );

        let chosen = Preferences {
            tree_view: TreeView::Filtered,
            sticky_path: false,
            row_counts: false,
            recent: false,
            text_size: TextSize::Compact,
            numbers: NumberFormat::Dot,
            dates: DateFormat::DayMonthYear,
            null: NullDisplay::Symbol,
            editor: EditorPrefs {
                font_size: EditorFontSize::Big,
                line_numbers: false,
                wrap: true,
                tab_width: TabWidth::Two,
            },
            reconnect_at_start: false,
        };
        store.set_preferences(&chosen).expect("save");
        assert_eq!(store.preferences().expect("read back"), chosen);

        // the `View options` of a tree row and the Preferences menu are one setting under one key
        assert_eq!(
            store.tree_view().expect("the view the menu wrote"),
            TreeView::Filtered
        );
        store
            .set_tree_view(TreeView::Grouped)
            .expect("the tree menu");
        assert_eq!(
            store
                .preferences()
                .expect("the view the tree wrote")
                .tree_view,
            TreeView::Grouped
        );

        // a choice a later build wrote for something this one does not know reads its default
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'huge' WHERE name = 'text_size'",
                [],
            )
            .expect("unknown size");
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'maybe' WHERE name = 'recent'",
                [],
            )
            .expect("unknown switch");
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'euro' WHERE name = 'numbers'",
                [],
            )
            .expect("unknown number format");
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'huge' WHERE name = 'editor_font_size'",
                [],
            )
            .expect("unknown editor size");
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = '9' WHERE name = 'tab_width'",
                [],
            )
            .expect("unknown tab width");
        assert_eq!(
            store.preferences().expect("unknown text"),
            Preferences {
                tree_view: TreeView::Grouped,
                text_size: TextSize::Normal,
                recent: true,
                numbers: NumberFormat::Plain,
                editor: EditorPrefs {
                    font_size: EditorFontSize::Normal,
                    line_numbers: false,
                    wrap: true,
                    tab_width: TabWidth::Four,
                },
                ..chosen
            }
        );
        assert_eq!(
            store.preferences().expect("unknown text").cell_format(),
            CellFormat {
                numbers: NumberFormat::Plain,
                dates: DateFormat::DayMonthYear,
                null: NullDisplay::Symbol,
            },
            "the grid reads its three choices as one format"
        );

        // the same for the two choices beside it: a wrong wiring of one of them reads the text a
        // later build wrote as a format this one does not have
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'mm/dd' WHERE name = 'dates'",
                [],
            )
            .expect("unknown date format");
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'nil' WHERE name = 'null'",
                [],
            )
            .expect("unknown null display");
        assert_eq!(
            store.preferences().expect("unknown text").cell_format(),
            CellFormat::default(),
            "every grid choice reads its default"
        );
    }

    // Two ids that read back as one connect one profile twice and leaves the other closed; a list
    // that is never cleared reconnects a connection the user closed before quitting.
    #[test]
    fn open_profiles_round_trips_and_an_empty_list_reads_as_no_open_connection() {
        let store = Store::open_in_memory().expect("in memory");
        assert_eq!(
            store.open_profiles().expect("never written"),
            Vec::<i64>::new()
        );

        store.set_open_profiles(&[3, 1]).expect("two");
        assert_eq!(store.open_profiles().expect("two"), [3, 1]);

        store.set_open_profiles(&[]).expect("none");
        assert_eq!(store.open_profiles().expect("none"), Vec::<i64>::new());

        // text this build did not write: keep the ids it can read, drop what it cannot
        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = '4, ,x,5' WHERE name = 'open_profiles'",
                [],
            )
            .expect("mixed text");
        assert_eq!(store.open_profiles().expect("mixed"), [4, 5]);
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

    // A pane the user dragged comes back at the width they left it, and a text this build cannot
    // read as a width leaves it at the width a first start draws.
    #[test]
    fn the_value_pane_width_is_stored_and_an_unreadable_one_falls_back() {
        let store = Store::open_in_memory().expect("in memory");
        assert_eq!(
            store.value_pane_width().expect("never set"),
            DEFAULT_VALUE_PANE_WIDTH
        );

        store.set_value_pane_width(480.5).expect("drag");
        assert_eq!(store.value_pane_width().expect("dragged"), 480.5);

        store
            .conn()
            .execute(
                "UPDATE app_settings SET value = 'wide' WHERE name = 'value_pane_width'",
                [],
            )
            .expect("unknown width");
        assert_eq!(
            store.value_pane_width().expect("unreadable"),
            DEFAULT_VALUE_PANE_WIDTH
        );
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

    // a threshold that comes back as the default after a restart, or a 0 read as "unset", asks on
    // every run of the user who turned the guard off; a key written under another name never comes
    // back at all.
    #[test]
    fn the_slow_row_threshold_survives_a_reopen_and_zero_stays_zero() {
        let dir = std::env::temp_dir().join(format!("osprey-slow-rows-{}", std::process::id()));
        let path = dir.join("store.sqlite3");
        {
            let store = Store::open(&path).expect("open");
            assert_eq!(store.slow_rows().expect("never set"), DEFAULT_SLOW_ROWS);
            store.set_slow_rows(250).expect("set");
        }
        let reopened = Store::open(&path).expect("reopen");
        assert_eq!(reopened.slow_rows().expect("read"), 250);
        reopened.set_slow_rows(0).expect("off");
        drop(reopened);

        let again = Store::open(&path).expect("reopen");
        assert_eq!(again.slow_rows().expect("read"), 0, "off stays off");
        drop(again);
        std::fs::remove_dir_all(&dir).expect("clean up");
    }
}
