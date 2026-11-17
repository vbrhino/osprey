//! The panels and the editor: the query log and the starred tables of the connection a tab runs on,
//! the objects its server listed, and what the tree, the log and the buffer ask for.

use super::App;
use crate::conn::config::DbKey;
use crate::db::catalog::CatalogObject;
use crate::db::protocol::Command;
use crate::kv::protocol::{KeyCursor, KvCommand};
use crate::kv::reply::{FOLDER_KEYS, page_command, view_command};
use crate::pulsar::messages::Ask;
use crate::pulsar::protocol::PulsarCommand;
use crate::pulsar::schema::Schema;
use crate::sql::script_as::{ScriptAs, ScriptSubject, script};
use crate::sql::table_query::TableQuery;
use crate::store::db::StoreError;
use crate::store::favorites::{SchemaMark, TableRef};
use crate::store::history::HistoryEntry;
use crate::store::profiles::Profile;
use crate::ui::console_strip;
use crate::ui::editor::EditorAction;
use crate::ui::explorer::{ExplorerAction, new_query_sql};
use crate::ui::history::HistoryAction;
use crate::ui::profiles::profile_color;
use crate::ui::tabs::{GroupReaders, TabOwner};

use super::{byte_at, cached_objects, editor_caret, named};

/// Queries the history panel asks the store for; the list is scrolled, never searched.
pub(super) const HISTORY_LIMIT: usize = 500;

/// The panel the editor of a tab whose console is unfolded is drawn in.
const EDITOR_PANEL: &str = "editor";

/// The panel the one-line console strip of a generated tab is drawn in; its own salt, so the editor
/// keeps the height the user dragged it to while the strip is on screen.
const CONSOLE_STRIP_PANEL: &str = "console strip";

/// How many tables and views the `Recent` branch of a database lists.
pub(super) const RECENT_LIMIT: usize = 10;

/// Takes the key presses out of this frame's input while a modal is open, so the panels behind it
/// read none; [`release_keys`] hands them back to the modal. A modal is known one frame after it
/// opens, so the key that opened it is not held.
pub(super) fn hold_keys_for_modal(ctx: &egui::Context) -> Vec<egui::Event> {
    if ctx.memory(|memory| memory.top_modal_layer().is_none()) {
        return Vec::new();
    }
    ctx.input_mut(|input| {
        let (keys, rest) = std::mem::take(&mut input.events)
            .into_iter()
            .partition(|event| matches!(event, egui::Event::Key { .. }));
        input.events = rest;
        keys
    })
}

/// Gives the key presses [`hold_keys_for_modal`] took back to the frame, for the modals drawn last.
pub(super) fn release_keys(ctx: &egui::Context, held: Vec<egui::Event>) {
    ctx.input_mut(|input| input.events.extend(held));
}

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
    /// Reads the history of the database the connection of `profile_id` runs in back into the panel;
    /// without such a database there is no list to read.
    pub(super) fn reload_history_of_context(&mut self, profile_id: i64) {
        let loaded = self
            .link(profile_id)
            .and_then(|link| link.session.context.clone())
            .and_then(|key| self.read_history(&key));
        self.set_history(loaded);
    }
    /// Reads the starred tables and the schema marks of `server_name` back into the cache of
    /// `profile_id`, the tree of which draws from them; a read that fails is only said of the
    /// connection on screen.
    pub(super) fn reload_favorites(&mut self, profile_id: i64, server_name: &str) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let stars = store.favorite_tables(server_name);
        let marks = store.schema_marks(server_name);
        let failed = match (&stars, &marks) {
            (Ok(_), Ok(_)) => None,
            (Err(error), _) => Some(format!("favorites are not shown: {error}")),
            (_, Err(error)) => Some(format!("schema marks are not shown: {error}")),
        };
        if let Some(link) = self.link_mut(profile_id) {
            if let Ok(stars) = stars {
                link.favorites = stars;
            }
            if let Ok(marks) = marks {
                link.schema_marks = marks;
            }
        }
        match failed {
            None if self.is_active(profile_id) => self.favorites_error = None,
            Some(error) if self.is_active(profile_id) => self.favorites_error = Some(error),
            _ => {}
        }
    }
    /// Reads the tables and views opened last on `server_name` back into the cache of `profile_id`,
    /// the tree of which draws them under its database; a read that fails is only said of the
    /// connection on screen.
    pub(super) fn reload_recents(&mut self, profile_id: i64, server_name: &str) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        match store.recent_objects(server_name, RECENT_LIMIT) {
            Ok(recents) => {
                if let Some(link) = self.link_mut(profile_id) {
                    link.recents = recents;
                }
                if self.is_active(profile_id) {
                    self.recents_error = None;
                }
            }
            Err(error) if self.is_active(profile_id) => {
                self.recents_error = Some(format!("recent tables are not shown: {error}"));
            }
            Err(_) => {}
        }
    }
    /// Records that the user opened `schema`.`name` in `database` of the connection `profile_id`
    /// holds, then reads the recent list back so the tree shows it; a store that refuses the write
    /// is said in the status line and the table the user opened is opened anyway.
    pub(super) fn touch_recent(
        &mut self,
        profile_id: i64,
        database: &str,
        schema: &str,
        name: &str,
    ) {
        let Some(server_name) = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|context| context.server_name.clone())
        else {
            return;
        };
        let key = DbKey {
            server_name,
            database: database.to_owned(),
        };
        match self
            .store
            .as_ref()
            .map(|store| store.touch_object(&key, schema, name))
        {
            Some(Ok(())) => self.reload_recents(profile_id, &key.server_name),
            Some(Err(error)) if self.is_active(profile_id) => {
                self.recents_error = Some(format!("recent tables are not saved: {error}"));
            }
            Some(Err(_)) | None => {}
        }
    }
    /// Carries out what the object tree of `profile_id` asked for: its catalog queries, its SELECTs,
    /// and its stars. They go to that connection, whichever tab is on screen, and the SQL it offers
    /// is typed into a tab that runs there.
    pub(super) fn apply_explorer_action(&mut self, profile_id: i64, action: ExplorerAction) {
        match action {
            ExplorerAction::Send(command) => self.send_to(profile_id, command),
            ExplorerAction::InsertSql(sql) => {
                self.focus_link(profile_id);
                self.tabs.active().editor.set_text(sql);
            }
            ExplorerAction::OpenTable {
                database,
                schema,
                name,
            } => self.open_table_tab(profile_id, &database, &schema, &name),
            ExplorerAction::NewQuery {
                database,
                schema,
                table,
            } => {
                self.open_new_query_tab(profile_id, &database, schema.as_deref(), table.as_deref())
            }
            ExplorerAction::ToggleFavorite { database, table } => {
                self.toggle_favorite(profile_id, &database, &table);
            }
            ExplorerAction::SetSchemaMark {
                database,
                schema,
                mark,
            } => self.set_schema_mark(profile_id, &database, &schema, mark),
            ExplorerAction::ScriptDefinition {
                database,
                schema,
                name,
            } => self.request_definition(profile_id, &database, &schema, &name),
            ExplorerAction::ScriptAs {
                database,
                schema,
                name,
                kind,
            } => self.request_script(profile_id, &database, &schema, &name, kind),
            ExplorerAction::SetConfirmWrites { database, on } => {
                self.set_confirm_writes(profile_id, &database, on);
            }
            ExplorerAction::SetTreeView(view) => self.set_tree_view(view),
        }
    }
    /// A click on a table name: its rows get a tab of their own, bound to the connection the tree
    /// hangs under, and the query that tab generates goes through the same gate as SQL the user
    /// typed. Clicking the table again focuses the tab it already has, filters and all.
    fn open_table_tab(&mut self, profile_id: i64, database: &str, schema: &str, name: &str) {
        self.touch_recent(profile_id, database, schema, name);
        self.tabs
            .open_table(profile_id, TableQuery::new(database, schema, name));
        self.run_table_query();
    }
    /// `New query` in the menu of a database, schema or table: a tab of their own bound to the
    /// connection the tree hangs under, running in the database the row names and prefilled when the
    /// row is a table. The tab the user was on keeps what it holds; the connection only moves when it
    /// runs in another database than the row names.
    fn open_new_query_tab(
        &mut self,
        profile_id: i64,
        database: &str,
        schema: Option<&str>,
        table: Option<&str>,
    ) {
        let running_in = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|context| context.database.clone());
        if running_in.as_deref() != Some(database) {
            self.send_to(profile_id, Command::UseDatabase(database.to_owned()));
        }
        let (title, text) = match (schema, table) {
            (Some(schema), Some(table)) => {
                self.touch_recent(profile_id, database, schema, table);
                (table.to_owned(), new_query_sql(schema, table))
            }
            (Some(schema), None) => (format!("{database}.{schema}"), String::new()),
            (None, _) => (database.to_owned(), String::new()),
        };
        self.tabs.add_for(Some(profile_id));
        let tab = self.tabs.active();
        tab.title = title;
        let end = text.chars().count();
        tab.editor.set_text(text);
        tab.editor.reveal(end);
    }
    /// A click on an index: its first documents get a tab of their own, bound to the connection the
    /// tree hangs under, and the search runs through the same gate as a request the user typed.
    /// The mapping of the index is asked for when nobody has it yet: its types pick the clauses.
    /// A tab opened for an index nobody has open yet opens the way the user left it, which is also
    /// what types the chips it reopens with.
    pub(super) fn open_index_tab(&mut self, profile_id: i64, index: &str) {
        let fresh = !self.tabs.has_index(profile_id, index);
        self.tabs.open_index(profile_id, index);
        if fresh {
            self.load_index_view(profile_id, index);
        }
        self.ask_index_fields(profile_id, index);
        self.run_index_query();
    }
    /// A click on a key: its value gets a tab of its own, bound to the connection the tree hangs
    /// under, reading a page of the kind the server reported for it.
    pub(super) fn open_key_tab(&mut self, profile_id: i64, key: &str) {
        let kind = self
            .link_mut(profile_id)
            .and_then(|link| link.tree.keys_mut())
            .and_then(|keys| keys.kind_of(key))
            .unwrap_or("")
            .to_owned();
        let command = view_command(key, &kind, &KeyCursor::Start);
        self.tabs.open_key(profile_id, key, &kind);
        // written by the app, not typed: the tab keeps its key
        self.editor_text.clone_from(&command);
        self.tabs.active().editor.set_text(command);
        self.read_key(profile_id, false);
    }
    /// Reads the readers of the `index`th consumer group of the stream on screen: what the value
    /// pane shows under the pill that was clicked. A read of its own, so the timeline on screen
    /// stays where it is.
    pub(super) fn read_group_readers(&mut self, profile_id: i64, index: usize) {
        if self.blocked(profile_id) {
            return;
        }
        let Some(key) = self.tabs.active().key_tab() else {
            return;
        };
        let Some(group) = key
            .header
            .as_ref()
            .and_then(|header| header.groups.get(index))
            .map(|group| group.name.clone())
        else {
            return;
        };
        let key = key.key.clone();
        self.readers_id += 1;
        let request_id = self.readers_id;
        if let Some(key) = self.tabs.active().key_tab_mut() {
            key.readers = Some(Box::new(GroupReaders::Loading {
                group: group.clone(),
                request_id,
            }));
        }
        self.send_kv(
            profile_id,
            KvCommand::KeyConsumers {
                request_id,
                key,
                group,
            },
        );
    }
    /// Reads a page of the key tab on screen: its first page, or the page after the cursor the last
    /// one left. The worker ships every page after the first into the set the tab already shows, so
    /// the rows on screen stay where they are.
    pub(super) fn read_key(&mut self, profile_id: i64, more: bool) {
        if self.blocked(profile_id) || self.refused_while_running(profile_id) {
            return;
        }
        let Some(tab) = self.tabs.active().key_tab() else {
            return;
        };
        let (key, kind) = (tab.key.clone(), tab.kind.clone());
        let filter = tab.filter.clone();
        let from = if more {
            tab.next.clone().unwrap_or(KeyCursor::Start)
        } else {
            KeyCursor::Start
        };
        let Some(query_id) = self.start_query_in_tab(profile_id, more) else {
            return;
        };
        if !more {
            self.clear_results();
        }
        self.query_sql = Some(page_command(&key, &kind, &from, &filter));
        self.send_kv(
            profile_id,
            KvCommand::ReadKey {
                query_id,
                key,
                kind,
                from,
                filter,
            },
        );
    }
    /// `Open as table` in the menu of a folder: its hashes as one table, a row per key, read once
    /// when the menu is used and never before. The keys come from what the tree already listed, and
    /// a folder larger than the table is cut to its limit here.
    pub(super) fn open_folder_tab(&mut self, profile_id: i64, prefix: &str) {
        let mut keys = self
            .link_mut(profile_id)
            .and_then(|link| link.tree.keys_mut())
            .map(|keys| keys.folder_keys(prefix))
            .unwrap_or_default();
        if keys.is_empty() {
            return;
        }
        let total = keys.len();
        keys.truncate(FOLDER_KEYS);
        self.tabs.open_folder(profile_id, prefix, keys, total);
        // written by the app, not typed: the tab keeps its folder
        self.editor_text.clone_from(&self.tabs.active().editor.text);
        self.read_folder(profile_id);
    }
    /// Reads the folder table on screen: one bounded `HSCAN` per key, pipelined by the Redis thread,
    /// shipped as the one set the tab shows.
    pub(super) fn read_folder(&mut self, profile_id: i64) {
        if self.blocked(profile_id) || self.refused_while_running(profile_id) {
            return;
        }
        let Some(folder) = self.tabs.active().folder_tab() else {
            return;
        };
        let keys = folder.keys.clone();
        let Some(query_id) = self.start_query_in_tab(profile_id, false) else {
            return;
        };
        self.clear_results();
        self.query_sql = Some(self.tabs.active().editor.text.clone());
        self.send_kv(profile_id, KvCommand::FolderTable { query_id, keys });
    }
    /// A click on a topic, or its `Stats` menu item: its page gets a tab of its own, bound to the
    /// connection the tree hangs under, reading the figures the broker sums for it.
    pub(super) fn open_topic_tab(&mut self, profile_id: i64, topic: &str) {
        let partitioned = self
            .link_mut(profile_id)
            .and_then(|link| link.tree.topics_mut())
            .is_some_and(|tree| tree.partitioned(topic));
        self.tabs.open_topic(profile_id, topic, partitioned);
        // written by the app, not typed: the tab keeps its topic
        self.editor_text.clone_from(&self.tabs.active().editor.text);
        self.read_topic_stats(profile_id);
        self.read_topic_schema(profile_id);
    }
    /// Reads the figures of the topic page on screen: the one stats request whose answer the broker
    /// already sums over the topic's partitions, so a topic split over sixty of them costs one call
    /// and not sixty.
    pub(super) fn read_topic_stats(&mut self, profile_id: i64) {
        if self.blocked(profile_id) || self.refused_while_running(profile_id) {
            return;
        }
        let Some(topic) = self.tabs.active().topic_tab() else {
            return;
        };
        let (topic, partitioned) = (topic.topic.clone(), topic.partitioned);
        let Some(query_id) = self.start_query_in_tab(profile_id, false) else {
            return;
        };
        self.clear_results();
        self.send_pulsar(
            profile_id,
            PulsarCommand::Stats {
                query_id,
                topic,
                partitioned,
            },
        );
    }
    /// Reads the schema of the topic page on screen: once per topic per connection, because a broker
    /// holds one definition per topic and every page of that topic shows the one it answered.
    pub(super) fn read_topic_schema(&mut self, profile_id: i64) {
        if self.blocked(profile_id) {
            return;
        }
        let Some(topic) = self
            .tabs
            .active()
            .topic_tab()
            .map(|topic| topic.topic.clone())
        else {
            return;
        };
        // what this connection already knows of the topic needs no second call of the broker
        if let Some(known) = self
            .link(profile_id)
            .and_then(|link| link.topic_schemas.get(&topic).cloned())
        {
            if let Some(page) = self.tabs.topic_page(profile_id, &topic) {
                page.schema = known;
            }
            return;
        }
        if let Some(link) = self.link_mut(profile_id) {
            link.topic_schemas.insert(topic.clone(), Schema::Waiting);
        }
        self.send_pulsar(profile_id, PulsarCommand::Schema { topic });
    }

    /// Reads the messages of the topic page on screen: a broker hands out one message per request,
    /// so this is a walk of `ask` requests on the broker thread, each answer listed on the page as it
    /// arrives, and Stop ends it between two of them.
    pub(super) fn read_topic_messages(&mut self, profile_id: i64, ask: Ask) {
        if self.blocked(profile_id) || self.refused_while_running(profile_id) {
            return;
        }
        let Some(topic) = self.tabs.active().topic_tab() else {
            return;
        };
        let (topic, partitioned) = (topic.topic.clone(), topic.partitioned);
        let Some(query_id) = self.start_query_in_tab(profile_id, false) else {
            return;
        };
        self.clear_results();
        if let Some(topic) = self.tabs.active().topic_tab_mut() {
            topic.ask = ask;
        }
        self.send_pulsar(
            profile_id,
            PulsarCommand::Messages {
                query_id,
                topic,
                partitioned,
                ask,
            },
        );
    }
    /// Stars or un-stars `table` in `database` of the server `profile_id` is connected to, then reads
    /// the stars back so the tree shows what the store now holds; the tree names the database, which
    /// need not be the one queries run in.
    fn toggle_favorite(&mut self, profile_id: i64, database: &str, table: &TableRef) {
        let Some(server_name) = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|context| context.server_name.clone())
        else {
            return;
        };
        let key = DbKey {
            server_name: server_name.clone(),
            database: database.to_owned(),
        };
        let favorite = !self.link(profile_id).is_some_and(|link| {
            link.favorites
                .get(database)
                .is_some_and(|tables| tables.contains(table))
        });
        match self
            .store
            .as_ref()
            .map(|store| store.set_favorite_table(&key, table, favorite))
        {
            Some(Ok(())) => self.reload_favorites(profile_id, &server_name),
            Some(Err(error)) => {
                self.favorites_error = Some(format!("favorites are not saved: {error}"));
            }
            None => {}
        }
    }
    /// Marks or unmarks `schema` in `database` of the server `profile_id` is connected to, then
    /// reads the marks back so the tree shows what the store now holds; the tree names the database,
    /// which need not be the one queries run in.
    fn set_schema_mark(
        &mut self,
        profile_id: i64,
        database: &str,
        schema: &str,
        mark: Option<SchemaMark>,
    ) {
        let Some(server_name) = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|context| context.server_name.clone())
        else {
            return;
        };
        let key = DbKey {
            server_name,
            database: database.to_owned(),
        };
        match self
            .store
            .as_ref()
            .map(|store| store.set_schema_mark(&key, schema, mark))
        {
            Some(Ok(())) => self.reload_favorites(profile_id, &key.server_name),
            Some(Err(error)) if self.is_active(profile_id) => {
                self.favorites_error = Some(format!("schema marks are not saved: {error}"));
            }
            _ => {}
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
            HistoryAction::FilterChanged => {
                let Some(profile_id) = self.sync_active_tab() else {
                    return;
                };
                self.reload_history_of_context(profile_id);
            }
        }
    }
    /// Stars or un-stars the entry, then reads the list back so its row shows the new star.
    fn set_history_favorite(&mut self, id: i64, favorite: bool) {
        match self
            .store
            .as_ref()
            .map(|store| store.set_history_favorite(id, favorite))
        {
            Some(Ok(())) => self.reload_history_of_active(),
            Some(Err(error)) => {
                self.history_error = Some(format!("the query is not starred: {error}"));
            }
            None => {}
        }
    }
    /// Removes the entry, then reads the list back so its row is gone.
    fn delete_history(&mut self, id: i64) {
        match self.store.as_ref().map(|store| store.delete_history(id)) {
            Some(Ok(())) => self.reload_history_of_active(),
            Some(Err(error)) => {
                self.history_error = Some(format!("the query is not deleted: {error}"));
            }
            None => {}
        }
    }
    /// Reads the query log of the connection the tab on screen runs on back into the panel.
    fn reload_history_of_active(&mut self) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        self.reload_history_of_context(profile_id);
    }
    /// Asks the DB thread of `profile_id` for the objects of `key` unless they are cached for it or
    /// on their way; completion, quick search and go-to-definition have nothing to offer without
    /// them. An engine without a catalog lists no objects.
    pub(super) fn request_catalog(&mut self, profile_id: i64, key: &DbKey) {
        let asked = self.link(profile_id).is_some_and(|link| {
            link.kind().caps().catalog
                && !link.catalog.contains_key(key)
                && link.catalog_pending.as_ref() != Some(key)
        });
        if !asked {
            return;
        }
        if let Some(link) = self.link_mut(profile_id) {
            link.catalog_pending = Some(key.clone());
        }
        self.send_to(
            profile_id,
            Command::LoadCatalog {
                database: key.database.clone(),
            },
        );
    }
    /// The console area of the tab on screen: its tab strip and bar, over the one-line strip of a
    /// generated tab or the buffer of any other tab. A folded console takes the height of one line
    /// and is not dragged; the buffer is resizable and keeps the height the user dragged it to.
    pub(super) fn show_console(&mut self, ui: &mut egui::Ui) -> Option<EditorAction> {
        let panel = if self.tabs.active().folds_console() {
            egui::Panel::top(CONSOLE_STRIP_PANEL).resizable(false)
        } else {
            egui::Panel::top(EDITOR_PANEL).resizable(true)
        };
        panel.show(ui, |ui| self.show_editor(ui)).inner
    }
    /// The tab strip, the editor bar and the buffer of this tab, over the objects of the database
    /// its connection runs in: what the buffer asks for comes back to the frame that drew it. The
    /// cursor egui keeps for the buffer is remembered with it, because that is where a name from the
    /// search goes.
    pub(super) fn show_editor(&mut self, ui: &mut egui::Ui) -> Option<EditorAction> {
        let (add, close) = ui.ctx().input_mut(|input| {
            (
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::T),
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::W),
            )
        });
        if add {
            self.tabs.add();
        }
        if close {
            self.tabs.close_active();
        }
        let Self { tabs, profiles, .. } = self;
        let profiles: &[Profile] = profiles;
        tabs.show_bar(ui, |profile_id| {
            profile_id.and_then(|profile_id| {
                profiles
                    .iter()
                    .find(|profile| profile.id == Some(profile_id))
                    .map(|profile| TabOwner {
                        folder: profile.folder.clone(),
                        environment: profile.environment,
                        color: profile_color(profile),
                        kind: profile.kind,
                        name: profile.name.clone(),
                    })
            })
        });
        self.sync_active_tab();
        self.show_editor_bar(ui);
        // A generated tab spends one line on the command it runs; the value gets the height.
        if self.tabs.active().folds_console() {
            let font = egui::FontId::monospace(self.preferences.editor.font_size.points());
            let tab = self.tabs.active();
            if console_strip::show_strip(ui, &tab.editor.text, &font) {
                tab.unfold_console();
            }
            return None;
        }
        // A tab whose engine does not complete from objects gets none: its buffer holds commands
        // that engine runs, and the objects of a SQL database would only offer names that cannot
        // run there.
        let objects: &[CatalogObject] = if self.tab_caps().completion {
            cached_objects(self.active, &self.links)
        } else {
            &[]
        };
        let kind = self.tab_kind();
        let snippets = self.settings.snippets();
        let prefs = self.preferences.editor;
        let tab = self.tabs.active();
        tab.editor.set_engine(kind);
        tab.editor.set_snippets(snippets);
        tab.editor.set_prefs(prefs);
        let asked = tab.editor.show(ui, objects);
        let (caret, range) = editor_caret(ui, &tab.editor.text);
        self.insert_at = caret;
        self.editor_selection = range;
        asked
    }
    /// The database the tab on screen runs its queries in, which is the one its search's objects
    /// came from.
    pub(super) fn current_database(&self) -> Option<String> {
        self.active_link()
            .and_then(|link| link.session.context.as_ref())
            .map(|context| context.database.clone())
    }
    /// Puts `name` in the buffer of the tab on screen where its cursor stood, leaving the rest of
    /// the buffer where it is; the cursor index counts characters, the buffer is cut at a byte.
    pub(super) fn insert_at_cursor(&mut self, name: &str) {
        let tab = self.tabs.active();
        let at = self.insert_at.min(tab.editor.text.chars().count());
        let byte = byte_at(&tab.editor.text, at);
        tab.editor.text.insert_str(byte, name);
        self.insert_at = at + name.chars().count();
    }
    /// Asks the DB thread of the connection on screen for the source of the object the editor names.
    /// The catalog decides which object that is: an identifier without a schema is the one it holds
    /// under that name, `dbo` first. A name the catalog does not know is said so instead of asking
    /// the server for an object that cannot be there.
    pub(super) fn go_to_definition(&mut self, schema: Option<&str>, name: &str) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        let found = {
            let objects = self.catalog_objects();
            match schema {
                Some(schema) => objects
                    .iter()
                    .find(|object| named(object, name, Some(schema))),
                None => objects
                    .iter()
                    .find(|object| named(object, name, Some("dbo")))
                    .or_else(|| objects.iter().find(|object| named(object, name, None))),
            }
            .map(|object| (object.schema.clone(), object.name.clone()))
        };
        match (found, self.current_database()) {
            (Some((schema, object)), Some(database)) => {
                self.request_definition(profile_id, &database, &schema, &object);
            }
            _ => self.definition_error = Some(format!("not found: {name}")),
        }
    }
    /// Asks the DB thread of `profile_id` for the source of one object, under an id that retires the
    /// answer of every earlier question, and for a tab titled after that object.
    pub(super) fn request_definition(
        &mut self,
        profile_id: i64,
        database: &str,
        schema: &str,
        object: &str,
    ) {
        self.definition_id += 1;
        self.definition_title = Some(object.to_owned());
        self.definition_find = None;
        self.definition_error = None;
        self.send_to(
            profile_id,
            Command::Definition {
                request_id: self.definition_id,
                database: database.to_owned(),
                schema: schema.to_owned(),
                object: object.to_owned(),
            },
        );
    }
    /// Asks for what the `kind` script of an object is generated from; the answer opens the
    /// script in a new tab.
    pub(super) fn request_script(
        &mut self,
        profile_id: i64,
        database: &str,
        schema: &str,
        object: &str,
        kind: ScriptAs,
    ) {
        self.definition_id += 1;
        self.definition_error = None;
        self.script_request = Some((kind, database.to_owned()));
        self.send_to(
            profile_id,
            Command::ScriptSubject {
                request_id: self.definition_id,
                database: database.to_owned(),
                schema: schema.to_owned(),
                object: object.to_owned(),
            },
        );
    }
    /// Opens the script the app asked for in a new tab of `profile_id` titled after it, or shows why
    /// the object cannot have it; an answer to a request since replaced is dropped.
    pub(super) fn show_script(
        &mut self,
        profile_id: i64,
        request_id: u64,
        subject: Result<ScriptSubject, String>,
    ) {
        if request_id != self.definition_id {
            return;
        }
        let Some((kind, database)) = self.script_request.take() else {
            return;
        };
        let script = subject.and_then(|subject| {
            // A table or view the user scripted is one they opened; a procedure is not.
            let opened = match &subject {
                ScriptSubject::Table { schema, name, .. } => Some((schema.clone(), name.clone())),
                ScriptSubject::Routine { .. } => None,
            };
            let name = match &subject {
                ScriptSubject::Table { name, .. } | ScriptSubject::Routine { name, .. } => name,
            };
            let title = format!("{} {name}", kind.label());
            script(kind, &database, &subject).map(|text| (title, text, opened))
        });
        match script {
            Ok((title, text, opened)) => {
                if let Some((schema, name)) = opened {
                    self.touch_recent(profile_id, &database, &schema, &name);
                }
                self.definition_error = None;
                self.tabs.add_for(Some(profile_id));
                let tab = self.tabs.active();
                tab.title = title;
                tab.editor.set_text(text);
            }
            Err(message) => self.definition_error = Some(message),
        }
    }
    /// Shows the source of an object in a new tab of `profile_id`, titled after it, leaving the
    /// buffer the user was typing where it was.
    pub(super) fn show_definition(&mut self, profile_id: i64, text: String) {
        self.definition_error = None;
        self.tabs.add_for(Some(profile_id));
        let tab = self.tabs.active();
        if let Some(title) = self.definition_title.take() {
            tab.title = title;
        }
        let at = self
            .definition_find
            .take()
            .and_then(|term| find_ignoring_case(&text, &term));
        tab.editor.set_text(text);
        if let Some(index) = at {
            tab.editor.reveal(index);
        }
    }
}

/// The character index of the first place `term` occurs in `text`, ignoring case.
pub(super) fn find_ignoring_case(text: &str, term: &str) -> Option<usize> {
    let fold = |letter: char| letter.to_lowercase().next().unwrap_or(letter);
    let term: Vec<char> = term.chars().map(fold).collect();
    if term.is_empty() {
        return None;
    }
    let letters: Vec<char> = text.chars().map(fold).collect();
    letters
        .windows(term.len())
        .position(|window| window == term.as_slice())
}
