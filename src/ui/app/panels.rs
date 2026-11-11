//! The side panels: the query log and the starred tables of the object tree.

use super::App;
use crate::conn::config::DbKey;
use crate::sql::table_query::TableQuery;
use crate::store::db::StoreError;
use crate::store::favorites::TableRef;
use crate::store::history::HistoryEntry;
use crate::ui::explorer::ExplorerAction;
use crate::ui::history::HistoryAction;

/// Queries the history panel asks the store for; the list is scrolled, never searched.
pub(super) const HISTORY_LIMIT: usize = 500;

impl App {
    /// The history of `key` with the text the panel's filter box holds; `None` when there is no
    /// store to ask.
    pub(super) fn read_history(
        &self,
        key: &DbKey,
    ) -> Option<Result<Vec<HistoryEntry>, StoreError>> {
        let store = self.store.as_ref()?;
        Some(store.history(key, self.history.filter(), HISTORY_LIMIT))
    }
    /// Puts what the store answered in the panel: the rows when it answered, the reason in the
    /// status line when it did not, and nothing when there was no store to ask. A list that came
    /// also retires an earlier failure to read or write one.
    pub(super) fn set_history(&mut self, loaded: Option<Result<Vec<HistoryEntry>, StoreError>>) {
        match loaded {
            Some(Ok(entries)) => {
                self.history.set_entries(entries);
                self.history_error = None;
            }
            Some(Err(error)) => {
                self.history_error = Some(format!("history is not shown: {error}"));
            }
            None => {}
        }
    }
    /// Reads the history of the database queries run in back into the panel; without such a
    /// database there is no list to read.
    pub(super) fn reload_history_of_context(&mut self) {
        let loaded = match self.link.session.context.as_ref() {
            Some(key) => self.read_history(key),
            None => None,
        };
        self.set_history(loaded);
    }
    /// Reads the starred tables of `server_name` back into the cache the tree draws from.
    pub(super) fn reload_favorites(&mut self, server_name: &str) {
        match self
            .store
            .as_ref()
            .map(|store| store.favorite_tables(server_name))
        {
            Some(Ok(favorites)) => {
                self.link.favorites = favorites;
                self.favorites_error = None;
            }
            Some(Err(error)) => {
                self.favorites_error = Some(format!("favorites are not shown: {error}"));
            }
            None => {}
        }
    }
    /// Carries out what the tree asked for: its catalog queries, its SELECTs, and its stars.
    pub(super) fn apply_explorer_action(&mut self, action: ExplorerAction) {
        match action {
            ExplorerAction::Send(command) => self.send(command),
            ExplorerAction::InsertSql(sql) => self.tabs.active().editor.set_text(sql),
            ExplorerAction::OpenTable {
                database,
                schema,
                name,
            } => self.open_table_tab(&database, &schema, &name),
            ExplorerAction::ToggleFavorite { database, table } => {
                self.toggle_favorite(&database, &table);
            }
            ExplorerAction::ScriptDefinition {
                database,
                schema,
                name,
            } => self.request_definition(&database, &schema, &name),
            ExplorerAction::SetConfirmWrites { database, on } => {
                self.set_confirm_writes(&database, on);
            }
        }
    }
    /// A click on a table name: its rows get a tab of their own, and the query that tab generates
    /// goes through the same gate as SQL the user typed. Clicking the table again focuses the tab
    /// it already has, filters and all.
    fn open_table_tab(&mut self, database: &str, schema: &str, name: &str) {
        let profile_id = self.tab_profile_id();
        self.tabs
            .open_table(profile_id, TableQuery::new(database, schema, name));
        self.run_table_query();
    }
    /// Stars or un-stars `table` in `database` of the connected server, then reads the stars back
    /// so the tree shows what the store now holds; the tree names the database, which need not be
    /// the one queries run in.
    fn toggle_favorite(&mut self, database: &str, table: &TableRef) {
        let Some(server_name) = self
            .link
            .session
            .context
            .as_ref()
            .map(|context| context.server_name.clone())
        else {
            return;
        };
        let key = DbKey {
            server_name: server_name.clone(),
            database: database.to_owned(),
        };
        let favorite = !self
            .link
            .favorites
            .get(database)
            .is_some_and(|tables| tables.contains(table));
        match self
            .store
            .as_ref()
            .map(|store| store.set_favorite_table(&key, table, favorite))
        {
            Some(Ok(())) => self.reload_favorites(&server_name),
            Some(Err(error)) => {
                self.favorites_error = Some(format!("favorites are not saved: {error}"));
            }
            None => {}
        }
    }
    /// Carries out what the query log asked for, against the editor, the worker and the store.
    pub(super) fn apply_history_action(&mut self, action: HistoryAction) {
        match action {
            HistoryAction::Load(sql) => self.tabs.active().editor.set_text(sql),
            HistoryAction::Run(sql) => {
                self.tabs.active().editor.set_text(sql.clone());
                self.run(sql);
            }
            HistoryAction::SetFavorite { id, favorite } => self.set_history_favorite(id, favorite),
            HistoryAction::Delete(id) => self.delete_history(id),
            HistoryAction::FilterChanged => self.reload_history_of_context(),
        }
    }
    /// Stars or un-stars the entry, then reads the list back so its row shows the new star.
    fn set_history_favorite(&mut self, id: i64, favorite: bool) {
        match self
            .store
            .as_ref()
            .map(|store| store.set_history_favorite(id, favorite))
        {
            Some(Ok(())) => self.reload_history_of_context(),
            Some(Err(error)) => {
                self.history_error = Some(format!("the query is not starred: {error}"));
            }
            None => {}
        }
    }
    /// Removes the entry, then reads the list back so its row is gone.
    fn delete_history(&mut self, id: i64) {
        match self.store.as_ref().map(|store| store.delete_history(id)) {
            Some(Ok(())) => self.reload_history_of_context(),
            Some(Err(error)) => {
                self.history_error = Some(format!("the query is not deleted: {error}"));
            }
            None => {}
        }
    }
}
