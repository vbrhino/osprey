//! The application window: the panes, the session state, and the DB thread behind them.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::CreationContext;
use egui::RichText;

use crate::conn::config::DbKey;
use crate::db::catalog::Node;
use crate::db::protocol::{Command, Event};
use crate::db::worker::{self, WorkerHandle};
use crate::store::db::{Store, StoreError};
use crate::store::favorites::TableRef;
use crate::store::history::HistoryEntry;
use crate::store::profiles::{Environment, Profile};
use crate::store::secrets::{self, SecretError};
use crate::ui::editor::{Editor, EditorAction};
use crate::ui::explorer::{Explorer, ExplorerAction};
use crate::ui::grid::{column_widths, show_grid};
use crate::ui::history::{HistoryAction, HistoryPanel};
use crate::ui::profiles::{ProfileAction, ProfileManager, environment_color};
use crate::ui::run_gate::{ConfirmDialog, ConfirmKind, Gate, decide};
use crate::ui::session::{Session, Status};

/// Rows of a result set sampled once for its column widths.
const SAMPLE_ROWS: usize = 200;

/// The narrowest width `column_widths` accepts for a sampled column.
const MIN_SAMPLED_WIDTH: f32 = 40.0;

/// The widest width `column_widths` accepts for a sampled column.
const MAX_SAMPLED_WIDTH: f32 = 400.0;

/// Shown when a keychain write would land on another store's profile: an in-memory store numbers
/// its profiles from 1 again, and the keychain account of id 1 belongs to the store on disk.
const PASSWORD_NOT_TOUCHED: &str = "the password is not touched: the store is not the file on disk";

/// Queries the history panel asks the store for; the list is scrolled, never searched.
const HISTORY_LIMIT: usize = 500;

/// Width of the object tree's panel before the user drags it.
const EXPLORER_WIDTH: f32 = 260.0;

/// Width of the query log's panel before the user drags it.
const HISTORY_WIDTH: f32 = 320.0;

/// Toggle in the editor bar that lets the next run write on a read-only connection.
const OVERRIDE: &str = "Allow writes for next run";

/// Button that asks the DB thread to stop the query it is running.
const CANCEL: &str = "Cancel";

/// What the status line says about a query whose cancel the DB thread has not answered yet.
const CANCELLING: &str = "cancelling…";

/// Where the app reads and writes profile passwords.
struct Keychain {
    password: fn(i64) -> Result<Option<String>, SecretError>,
    set_password: fn(i64, &str) -> Result<(), SecretError>,
    delete_password: fn(i64) -> Result<(), SecretError>,
}

impl Default for Keychain {
    /// The OS keychain, which is what every app started by `App::new` talks to.
    fn default() -> Self {
        Self {
            password: secrets::password,
            set_password: secrets::set_password,
            delete_password: secrets::delete_password,
        }
    }
}

/// The window: connection bar, SQL editor, result sets and status line, fed by the DB thread.
pub struct App {
    worker: WorkerHandle,
    session: Session,
    /// Profiles, history and favorite tables; None when not even an in-memory store opened.
    store: Option<Store>,
    /// Why the store is not the file on disk; while it is set, the keychain is left alone.
    store_error: Option<String>,
    /// Why the last query was not recorded in the history, or the list not read.
    history_error: Option<String>,
    /// Why the starred tables could not be read or changed.
    favorites_error: Option<String>,
    /// Why the last switch of the connection to another database failed.
    use_error: Option<String>,
    /// Why the confirm-before-write setting of the current database could not be read or written.
    settings_error: Option<String>,
    keychain: Keychain,
    /// The saved connections, listed while no connection is open.
    profiles: ProfileManager,
    /// The profile the open connection was made from, kept without its password.
    connected: Option<Profile>,
    editor: Editor,
    /// The object tree of the connected server.
    explorer: Explorer,
    /// The query log of the database queries run in.
    history: HistoryPanel,
    /// Starred tables by database, as the store holds them for the connected server.
    favorites: BTreeMap<String, Vec<TableRef>>,
    /// The write override of the editor bar: spent by the run it was asked for.
    override_on: bool,
    /// The run the gate wants asked about, while its dialog is open.
    confirm: Option<ConfirmDialog>,
    /// Whether writes to the database queries run in are confirmed first; unset means off.
    confirm_writes: bool,
    /// A cancel the DB thread has not answered yet.
    cancelling: bool,
    selected_set: usize,
    widths: Vec<Vec<f32>>,
}

impl App {
    /// Starts the DB thread, which asks the window for a repaint whenever it sends an event, and
    /// opens the store the profiles and history live in.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let (store, store_error) = open_store(Store::open_default);
        Self::with_worker(
            worker::spawn(move || ctx.request_repaint()),
            store,
            store_error,
        )
    }

    /// The app around an already running `worker`, on `store` and the reason it is not the file.
    fn with_worker(
        worker: WorkerHandle,
        store: Option<Store>,
        store_error: Option<String>,
    ) -> Self {
        let mut app = Self {
            worker,
            session: Session::default(),
            store,
            store_error,
            history_error: None,
            keychain: Keychain::default(),
            profiles: ProfileManager::new(Vec::new()),
            connected: None,
            editor: Editor::new(),
            explorer: Explorer::new(),
            history: HistoryPanel::new(),
            favorites: BTreeMap::new(),
            favorites_error: None,
            use_error: None,
            settings_error: None,
            override_on: false,
            confirm: None,
            confirm_writes: false,
            cancelling: false,
            selected_set: 0,
            widths: Vec::new(),
        };
        app.reload_profiles();
        app
    }

    /// Hands every event that arrived since the last frame to the tree first, then to the session
    /// and the connection manager, waiting for none of them.
    fn drain_events(&mut self) {
        while let Ok(event) = self.worker.events.try_recv() {
            if self.explorer.apply(&event) {
                continue;
            }
            match &event {
                Event::ConnectFailed { message } => {
                    self.connected = None;
                    self.profiles.set_error(Some(message.clone()));
                }
                Event::Connected { .. } => {
                    self.profiles.set_error(None);
                    self.use_error = None;
                    self.settings_error = None;
                    self.retire_run_state();
                    self.explorer.reset();
                    self.request_databases();
                }
                Event::Disconnected => {
                    self.connected = None;
                    self.profiles.set_error(None);
                    self.use_error = None;
                    self.retire_run_state();
                    self.explorer.reset();
                }
                Event::ContextChanged(key) => {
                    self.use_error = None;
                    // The question names the database its script runs in, so it goes with the
                    // database it was asked for; answering it after a switch would run the script
                    // somewhere the user never agreed to.
                    self.confirm = None;
                    self.load_confirm_writes(key);
                    self.set_history(self.read_history(key));
                    self.reload_favorites(&key.server_name);
                }
                Event::UseFailed { database, message } => {
                    self.use_error = Some(format!("cannot use {database}: {message}"));
                }
                _ => {}
            }
            self.session.apply(event);
            if !self.session.is_running() {
                self.cancelling = false;
            }
        }
    }

    /// Asks the tree for the databases of the server it is on; the tree marks that node loading,
    /// so a connection costs one catalog query however long it stays open.
    fn request_databases(&mut self) {
        if let Some(command) = self.explorer.request(Node::Databases) {
            self.send(command);
        }
    }

    /// The history of `key` with the text the panel's filter box holds; `None` when there is no
    /// store to ask.
    fn read_history(&self, key: &DbKey) -> Option<Result<Vec<HistoryEntry>, StoreError>> {
        let store = self.store.as_ref()?;
        Some(store.history(key, self.history.filter(), HISTORY_LIMIT))
    }

    /// Puts what the store answered in the panel: the rows when it answered, the reason in the
    /// status line when it did not, and nothing when there was no store to ask. A list that came
    /// also retires an earlier failure to read or write one.
    fn set_history(&mut self, loaded: Option<Result<Vec<HistoryEntry>, StoreError>>) {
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
    fn reload_history_of_context(&mut self) {
        let loaded = match self.session.context.as_ref() {
            Some(key) => self.read_history(key),
            None => None,
        };
        self.set_history(loaded);
    }

    /// Reads the starred tables of `server_name` back into the cache the tree draws from.
    fn reload_favorites(&mut self, server_name: &str) {
        match self
            .store
            .as_ref()
            .map(|store| store.favorite_tables(server_name))
        {
            Some(Ok(favorites)) => {
                self.favorites = favorites;
                self.favorites_error = None;
            }
            Some(Err(error)) => {
                self.favorites_error = Some(format!("favorites are not shown: {error}"));
            }
            None => {}
        }
    }

    /// The run state a connection leaves behind: its open question, the override that was ticked
    /// for it, and the setting of the database it ran in belong to that connection, not the next.
    fn retire_run_state(&mut self) {
        self.confirm = None;
        self.override_on = false;
        self.confirm_writes = false;
    }

    /// Whether the open connection is one the worker gates: the profile it was made from.
    fn read_only(&self) -> bool {
        self.connected
            .as_ref()
            .is_some_and(|profile| profile.cfg.read_only)
    }

    /// The confirm-before-write setting of `key` as the app shows and uses it: what the store holds,
    /// or the default it stores for a database reached through an environment where writes are
    /// sensitive. Unset means off, and nothing is stored for an environment that is not sensitive.
    fn load_confirm_writes(&mut self, key: &DbKey) {
        let sensitive = self.connected.as_ref().is_some_and(|profile| {
            matches!(
                profile.environment,
                Environment::Acceptance | Environment::Production
            )
        });
        let Some(store) = self.store.as_ref() else {
            self.confirm_writes = false;
            return;
        };
        match store.confirm_writes(key) {
            Ok(Some(on)) => {
                self.confirm_writes = on;
                self.settings_error = None;
            }
            Ok(None) if sensitive => match store.set_confirm_writes(key, true) {
                Ok(()) => {
                    self.confirm_writes = true;
                    self.settings_error = None;
                }
                Err(error) => {
                    self.confirm_writes = false;
                    self.settings_error = Some(format!("confirm writes is not saved: {error}"));
                }
            },
            Ok(None) => {
                self.confirm_writes = false;
                self.settings_error = None;
            }
            // A setting that cannot be read is unknown, and an unknown database of a sensitive
            // environment is asked about rather than trusted.
            Err(error) => {
                self.confirm_writes = sensitive;
                self.settings_error = Some(format!("confirm writes is not shown: {error}"));
            }
        }
    }

    /// Turns confirm-before-write for the database queries run in over in the store, and shows what
    /// the store took; a store that refuses leaves the bar on what it still holds, and an app with no
    /// store at all already says in red why nothing is saved.
    fn toggle_confirm_writes(&mut self) {
        let Some(key) = self.session.context.clone() else {
            return;
        };
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let on = !self.confirm_writes;
        match store.set_confirm_writes(&key, on) {
            Ok(()) => {
                self.confirm_writes = on;
                self.settings_error = None;
            }
            Err(error) => {
                self.settings_error = Some(format!("confirm writes is not saved: {error}"));
            }
        }
    }

    /// Starts `sql` as a query, through the run gate: what the gate wants asked about opens a dialog
    /// instead of running. A query already running, a question already open, or no connection to run
    /// it on, ignores it.
    fn run(&mut self, sql: String) {
        if self.session.server.is_none() || self.session.is_running() || self.confirm.is_some() {
            return;
        }
        match decide(
            &sql,
            self.read_only(),
            self.override_on,
            self.confirm_writes,
        ) {
            Gate::Run { allow_write } => self.send_run(sql, allow_write),
            Gate::Confirm { kind, reason } => {
                self.override_on = false;
                let database = self
                    .session
                    .context
                    .as_ref()
                    .map_or(String::new(), |context| context.database.clone());
                self.confirm = Some(ConfirmDialog::new(sql, database, kind, reason));
            }
        }
    }

    /// Sends the run the gate allowed: the override is spent by it, the script is filed under the
    /// database it runs in, and the session counts it under a new id.
    fn send_run(&mut self, sql: String, allow_write: bool) {
        self.override_on = false;
        self.record(&sql);
        let query_id = self.session.start_query();
        self.selected_set = 0;
        self.widths.clear();
        self.send(Command::Execute {
            query_id,
            sql,
            allow_write,
        });
    }

    /// Files `sql` under the database it runs in and shows it in the log; a query with no database
    /// yet is not recorded, and a store that will not take it says so in the status line.
    fn record(&mut self, sql: &str) {
        let written = match self.session.context.as_ref() {
            Some(key) => self
                .store
                .as_ref()
                .map(|store| store.record_query(key, sql, now_ms())),
            None => None,
        };
        match written {
            Some(Ok(())) => self.reload_history_of_context(),
            Some(Err(error)) => {
                self.history_error = Some(format!("history is not saved: {error}"));
            }
            None => {}
        }
    }

    /// Carries out what the connection manager asked for, against the store and the keychain.
    fn apply_action(&mut self, action: ProfileAction) {
        match action {
            ProfileAction::Connect(profile) => self.connect(profile),
            ProfileAction::Save { profile, password } => self.save(profile, password),
            ProfileAction::Delete(id) => self.delete(id),
        }
    }

    /// Opens the connection a profile describes; its password comes from its keychain entry.
    fn connect(&mut self, profile: Profile) {
        let password = match profile.id {
            Some(id) => match (self.keychain.password)(id) {
                Ok(password) => password.unwrap_or_default(),
                Err(error) => {
                    self.profiles.set_error(Some(error.to_string()));
                    return;
                }
            },
            // A profile that was never saved has no id, so no keychain entry to read.
            None => String::new(),
        };
        self.profiles.set_error(None);

        let mut connected = profile;
        connected.cfg.password.clear();
        let mut cfg = connected.cfg.clone();
        cfg.password = password;

        self.connected = Some(connected);
        self.send(Command::Connect(cfg));
    }

    /// Writes the profile, then its password when the form typed one, and shows the list again.
    fn save(&mut self, profile: Profile, password: Option<String>) {
        let Some(store) = self.store.as_ref() else {
            self.profiles.set_error(self.store_error.clone());
            return;
        };
        let id = match store.save_profile(&profile) {
            Ok(id) => id,
            Err(error) => {
                self.profiles.set_error(Some(error.to_string()));
                return;
            }
        };
        let keychain = match (password, self.store_error.is_none()) {
            (Some(password), true) => (self.keychain.set_password)(id, &password)
                .err()
                .map(|error| error.to_string()),
            (Some(_), false) => Some(PASSWORD_NOT_TOUCHED.to_owned()),
            (None, _) => None,
        };
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profiles.set_error(Some(message));
        }
    }

    /// Removes the profile and its keychain entry, and shows the list again.
    fn delete(&mut self, id: i64) {
        let Some(store) = self.store.as_ref() else {
            self.profiles.set_error(self.store_error.clone());
            return;
        };
        if let Err(error) = store.delete_profile(id) {
            self.profiles.set_error(Some(error.to_string()));
            return;
        }
        let keychain = if self.store_error.is_none() {
            (self.keychain.delete_password)(id)
                .err()
                .map(|error| error.to_string())
        } else {
            Some(PASSWORD_NOT_TOUCHED.to_owned())
        };
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profiles.set_error(Some(message));
        }
    }

    /// Carries out what the tree asked for: its catalog queries, its SELECTs, and its stars.
    fn apply_explorer_action(&mut self, action: ExplorerAction) {
        match action {
            ExplorerAction::Send(command) => self.send(command),
            ExplorerAction::InsertSql(sql) => self.editor.set_text(sql),
            ExplorerAction::ToggleFavorite { database, table } => {
                self.toggle_favorite(&database, &table);
            }
        }
    }

    /// Stars or un-stars `table` in `database` of the connected server, then reads the stars back
    /// so the tree shows what the store now holds; the tree names the database, which need not be
    /// the one queries run in.
    fn toggle_favorite(&mut self, database: &str, table: &TableRef) {
        let Some(server_name) = self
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
    fn apply_history_action(&mut self, action: HistoryAction) {
        match action {
            HistoryAction::Load(sql) => self.editor.set_text(sql),
            HistoryAction::Run(sql) => {
                self.editor.set_text(sql.clone());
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

    /// Reads the saved profiles back into the manager; a store that cannot be read says so there.
    fn reload_profiles(&mut self) {
        match self.store.as_ref().map(Store::profiles) {
            Some(Ok(profiles)) => self.profiles.set_profiles(profiles),
            Some(Err(error)) => self.profiles.set_error(Some(error.to_string())),
            None => {}
        }
    }

    /// Sends `command` to the DB thread; a closed channel means that thread stopped.
    fn send(&mut self, command: Command) {
        if self.worker.commands.send(command).is_err() {
            self.session.status = Status::Failed("the database thread stopped".to_owned());
        }
    }

    /// Asks the DB thread to stop the query it is running: the flag is the only way to reach a
    /// thread that reads no commands while it is inside a query.
    fn request_cancel(&mut self) {
        if !self.session.is_running() {
            return;
        }
        self.worker.cancel.store(true, Ordering::Relaxed);
        self.cancelling = true;
    }

    /// Samples the widths of set `index` on the first frame it has rows and keeps them after that;
    /// a set without rows has nothing to sample and stays without widths.
    fn ensure_widths(&mut self, index: usize, char_width: f32) {
        self.widths.resize(self.session.sets.len(), Vec::new());
        if self.session.sets[index].row_count() == 0 || !self.widths[index].is_empty() {
            return;
        }
        self.widths[index] = column_widths(
            &self.session.sets[index],
            SAMPLE_ROWS,
            char_width,
            MIN_SAMPLED_WIDTH,
            MAX_SAMPLED_WIDTH,
        );
    }

    /// The bar of an open connection: the profile it was made from in that environment's colour,
    /// the server line, and the way to close it.
    fn show_connection(&mut self, ui: &mut egui::Ui) {
        let Some(server) = self.session.server.as_deref() else {
            ui.label("Not connected");
            return;
        };
        let color = self
            .connected
            .as_ref()
            .map_or(ui.visuals().panel_fill, |profile| {
                environment_color(profile.environment)
            });
        let text = bar_text(color);
        let mut disconnect = false;
        let mut toggle_writes = false;
        let has_database = self.session.context.is_some();
        let writes_confirmed = self.confirm_writes;

        egui::Frame::new()
            .fill(color)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(profile) = self.connected.as_ref() {
                        ui.label(RichText::new(profile_label(profile)).color(text).strong());
                        if profile.cfg.read_only {
                            ui.label(RichText::new("READ ONLY").color(text).strong());
                        }
                    }
                    ui.label(RichText::new(server).color(text));
                    if has_database
                        && ui
                            .selectable_label(
                                writes_confirmed,
                                confirm_writes_label(writes_confirmed),
                            )
                            .clicked()
                    {
                        toggle_writes = true;
                    }
                    disconnect = ui.button("Disconnect").clicked();
                });
            });

        if toggle_writes {
            self.toggle_confirm_writes();
        }
        if disconnect {
            self.send(Command::Disconnect);
        }
    }

    /// The bar above the editor: the write override of a read-only connection, and the way to stop
    /// a query that runs, by button or by Esc.
    fn show_editor_bar(&mut self, ui: &mut egui::Ui) {
        if self.session.server.is_none() {
            return;
        }
        let read_only = self.read_only();
        ui.horizontal(|ui| {
            if read_only {
                ui.checkbox(&mut self.override_on, OVERRIDE);
            }
            if self.session.is_running() && (ui.button(CANCEL).clicked() || escape_pressed(ui)) {
                self.request_cancel();
            }
        });
    }

    /// The dialog of the run the gate wants asked about: its answer sends that run, or drops it
    /// without a command and without a line in the log.
    fn show_confirm(&mut self, ui: &mut egui::Ui) {
        let Some(mut dialog) = self.confirm.take() else {
            return;
        };
        match dialog.show(ui.ctx()) {
            // Only the override lets a write through a gate: a write question confirms a write the
            // connection itself already allows.
            Some(true) => {
                let allow_write = dialog.kind() == ConfirmKind::Override;
                self.send_run(dialog.sql().to_owned(), allow_write);
            }
            Some(false) => {}
            None => self.confirm = Some(dialog),
        }
    }

    /// The saved connections, and the attempt one of them asks for; the only way in while no
    /// connection is open.
    fn show_connections(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        egui::Window::new("Connections")
            .collapsible(false)
            .show(ui.ctx(), |ui| action = self.profiles.show(ui));
        if let Some(action) = action {
            self.apply_action(action);
        }
    }

    /// The tree on the left and the query log on the right: both belong to an open connection,
    /// and what either one asked for is carried out before the next panel is laid out.
    fn show_panels(&mut self, ui: &mut egui::Ui) {
        if self.session.server.is_none() {
            return;
        }

        let current_db = self
            .session
            .context
            .as_ref()
            .map(|context| context.database.as_str());
        let actions = egui::Panel::left("explorer")
            .resizable(true)
            .default_size(EXPLORER_WIDTH)
            .show(ui, |ui| self.explorer.show(ui, current_db, &self.favorites))
            .inner;
        for action in actions {
            self.apply_explorer_action(action);
        }

        let action = egui::Panel::right("history")
            .resizable(true)
            .default_size(HISTORY_WIDTH)
            .show(ui, |ui| self.history.show(ui, now_ms()))
            .inner;
        if let Some(action) = action {
            self.apply_history_action(action);
        }
    }

    /// The result sets of the latest query: a tab per set, and the grid of the selected one.
    fn show_results(&mut self, ui: &mut egui::Ui) {
        if self.session.sets.is_empty() {
            return;
        }

        ui.horizontal_wrapped(|ui| {
            for (index, set) in self.session.sets.iter().enumerate() {
                let label = format!("Result {} ({} rows)", index + 1, set.row_count());
                if ui
                    .selectable_label(index == self.selected_set, label)
                    .clicked()
                {
                    self.selected_set = index;
                }
            }
        });
        ui.separator();

        let index = self.selected_set;
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let char_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font_id, '0'));
        self.ensure_widths(index, char_width);

        let set = &self.session.sets[index];
        if self.widths[index].is_empty() {
            let flat = vec![MIN_SAMPLED_WIDTH; set.columns().len()];
            show_grid(ui, set, &flat, None);
        } else {
            show_grid(ui, set, &self.widths[index], None);
        }
    }

    /// The status line: why nothing is saved, what a panel could not read or write, why the last
    /// database switch failed, and what the last query did — the failures in red.
    fn show_status(&self, ui: &mut egui::Ui) {
        let color = ui.visuals().error_fg_color;
        for error in self
            .store_error
            .iter()
            .chain(self.history_error.iter())
            .chain(self.favorites_error.iter())
            .chain(self.use_error.iter())
            .chain(self.settings_error.iter())
        {
            ui.colored_label(color, error);
        }

        let failed = matches!(self.session.status, Status::Failed(_));
        let text = if self.cancelling && self.session.is_running() {
            Some(CANCELLING.to_owned())
        } else {
            status_text(&self.session.status)
        };
        match text {
            Some(text) if failed => {
                ui.colored_label(color, text);
            }
            Some(text) => {
                ui.label(text);
            }
            None => {}
        }
    }
}

/// The store profiles and history are kept in, and why it is not the file on disk.
///
/// An in-memory store keeps the app usable when the data directory cannot be written. A store that
/// cannot be opened at all leaves the app with nothing to save to, which is what the message says.
fn open_store(open: impl FnOnce() -> Result<Store, StoreError>) -> (Option<Store>, Option<String>) {
    match open() {
        Ok(store) => (Some(store), None),
        Err(error) => (
            Store::open_in_memory().ok(),
            Some(format!("history and profiles are not saved: {error}")),
        ),
    }
}

/// Milliseconds since the unix epoch, the clock the history timestamps run on.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

/// The text colour that stays readable on a bar filled with `color`.
fn bar_text(color: egui::Color32) -> egui::Color32 {
    if color.intensity() > 0.5 {
        egui::Color32::BLACK
    } else {
        egui::Color32::WHITE
    }
}

/// How the bar names the connected profile: its folder, its name, its environment.
fn profile_label(profile: &Profile) -> String {
    if profile.folder.is_empty() {
        format!("{} · {}", profile.name, profile.environment.label())
    } else {
        format!(
            "{} / {} · {}",
            profile.folder,
            profile.name,
            profile.environment.label()
        )
    }
}

/// What the status line says about `status`: nothing while no query has run yet.
fn status_text(status: &Status) -> Option<String> {
    match status {
        Status::Idle => None,
        Status::Running { rows } => Some(format!("{rows} rows…")),
        Status::Done { rows, elapsed } => {
            let secs = elapsed.as_secs_f64();
            Some(format!("{rows} rows in {secs:.2} s"))
        }
        Status::Failed(message) => Some(message.clone()),
    }
}

/// How the bar names the confirm-before-write setting of the database queries run in.
fn confirm_writes_label(on: bool) -> String {
    format!("Confirm writes: {}", if on { "on" } else { "off" })
}

/// Whether Esc was pressed this frame, taken out of the input so nothing else answers to it.
fn escape_pressed(ui: &egui::Ui) -> bool {
    ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();

        egui::Panel::top("connection").show(ui, |ui| self.show_connection(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.show_status(ui));
        self.show_panels(ui);
        let asked = egui::Panel::top("editor").resizable(true).show(ui, |ui| {
            self.show_editor_bar(ui);
            self.editor.show(ui, &[])
        });
        egui::CentralPanel::default().show(ui, |ui| self.show_results(ui));

        // only the run is carried out here; the plan question and the definition are not wired up
        // in the app yet.
        if let Some(EditorAction::Run(sql)) = asked.inner {
            self.run(sql);
        }
        self.show_confirm(ui);
        if self.session.server.is_none() {
            self.show_connections(ui);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.worker.commands.send(Command::Shutdown);
    }
}

#[cfg(test)]
mod tests;
