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

        // the plan and definition requests need the objects of the current database, which the app
        // does not hold yet.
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
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Mutex, PoisonError};
    use std::time::{Duration, Instant};

    use super::*;
    use crate::conn::config::{ConnConfig, DbKey};
    use crate::db::catalog::Item;
    use crate::model::result::{ColumnMeta, ResultSet};
    use crate::store::profiles::Environment;

    /// How wide a character is taken to be while sampling; the grid only has to agree with itself.
    const CHAR_WIDTH: f32 = 8.0;

    /// Why a test app has no store, as `open_store` would have written it.
    const NOT_SAVED: &str =
        "history and profiles are not saved: store: no data directory on this system";

    /// The fake keychain's entries: profile id → password.
    static KEYCHAIN: Mutex<BTreeMap<i64, String>> = Mutex::new(BTreeMap::new());

    /// Ids the fake keychain refuses, so the error paths are reachable without a real keychain.
    static BROKEN: Mutex<Vec<i64>> = Mutex::new(Vec::new());

    /// Whether the fake keychain refuses `id`.
    fn broken(id: i64) -> bool {
        BROKEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&id)
    }

    /// The fake keychain: entries by id, and a refusal for the ids a test marked broken.
    fn fake_keychain() -> Keychain {
        Keychain {
            password: fake_password,
            set_password: fake_set,
            delete_password: fake_delete,
        }
    }

    fn fake_password(id: i64) -> Result<Option<String>, SecretError> {
        if broken(id) {
            return Err(SecretError("cannot unlock the keychain".to_owned()));
        }
        Ok(KEYCHAIN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&id)
            .cloned())
    }

    fn fake_set(id: i64, password: &str) -> Result<(), SecretError> {
        if broken(id) {
            return Err(SecretError("cannot unlock the keychain".to_owned()));
        }
        KEYCHAIN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, password.to_owned());
        Ok(())
    }

    fn fake_delete(id: i64) -> Result<(), SecretError> {
        if broken(id) {
            return Err(SecretError("cannot unlock the keychain".to_owned()));
        }
        KEYCHAIN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id);
        Ok(())
    }

    /// What the fake keychain holds for `id`.
    fn stored_password(id: i64) -> Option<String> {
        KEYCHAIN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&id)
            .cloned()
    }

    /// What the fake keychain holds for `id`, written by the test itself.
    fn seed_password(id: i64, password: &str) {
        KEYCHAIN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, password.to_owned());
    }

    /// An app on channels the test holds instead of a DB thread: its sent commands and its event
    /// sender, on a fake keychain so no test reaches this machine's.
    fn app_on_channels(
        store: Option<Store>,
        store_error: Option<String>,
    ) -> (App, Receiver<Command>, Sender<Event>) {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let mut app = App::with_worker(
            WorkerHandle {
                commands,
                events: received,
                cancel: Arc::new(AtomicBool::new(false)),
            },
            store,
            store_error,
        );
        app.keychain = fake_keychain();
        (app, sent, events)
    }

    /// An app on a store of its own.
    fn app_on_test_channels() -> (App, Receiver<Command>, Sender<Event>) {
        app_on_channels(
            Some(Store::open_in_memory().expect("in memory store")),
            None,
        )
    }

    /// The store the test app writes to.
    fn store(app: &App) -> &Store {
        app.store.as_ref().expect("the test store")
    }

    /// A saved profile as the store hands it back: no password, `read_only` as given.
    fn profile(
        id: Option<i64>,
        folder: &str,
        name: &str,
        env: Environment,
        read_only: bool,
    ) -> Profile {
        Profile {
            id,
            folder: folder.to_owned(),
            name: name.to_owned(),
            environment: env,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "example.test".to_owned(),
                port: 1433,
                database: None,
                user: "sa".to_owned(),
                password: String::new(),
                trust_cert: true,
                encrypt: true,
                read_only,
            },
        }
    }

    /// `count` columns named `c0..`, of the type the grid does not care about.
    fn columns(count: usize) -> Vec<ColumnMeta> {
        (0..count)
            .map(|index| ColumnMeta {
                name: format!("c{index}"),
                type_name: "int".to_owned(),
            })
            .collect()
    }

    /// A chunk of `rows` rows of `count` columns, every cell holding `value`.
    fn chunk(count: usize, rows: usize, value: &str) -> ResultSet {
        let mut set = ResultSet::new(columns(count));
        for _ in 0..rows * count {
            set.push_cell(|text| {
                text.push_str(value);
                true
            })
            .unwrap();
        }
        set
    }

    /// Connects `app` and starts one query on it, returning the id the worker reports under.
    fn connected_query(app: &mut App, sql: &str) -> u64 {
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.run(sql.to_owned());
        app.session.query_id
    }

    /// The shapes `pane` draws: the second of two frames, because a window lays out its contents
    /// on the frame after the one that opened it.
    fn shapes(mut pane: impl FnMut(&mut egui::Ui)) -> Vec<egui::epaint::ClippedShape> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        ctx.run_ui(input.clone(), &mut pane)
            .drop_without_applying_deltas();
        let output = ctx.run_ui(input, pane);
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        shapes
    }

    /// The text `pane` shows the user.
    fn texts(pane: impl FnMut(&mut egui::Ui)) -> Vec<String> {
        text_of(&shapes(pane))
    }

    /// The text drawn in `shapes`.
    fn text_of(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            })
            .map(str::to_owned)
            .collect()
    }

    /// The text `pane` shows, with the colour its first section is laid out in.
    fn colored(pane: impl FnMut(&mut egui::Ui)) -> Vec<(String, egui::Color32)> {
        shapes(pane)
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    let color = text.galley.job.sections.first()?.format.color;
                    Some((text.galley.text().to_owned(), color))
                }
                _ => None,
            })
            .collect()
    }

    /// The width left for the middle of the window once `pane` has laid out its panels.
    fn middle_width(mut pane: impl FnMut(&mut egui::Ui)) -> f32 {
        let ctx = egui::Context::default();
        let mut width = 0.0;
        ctx.run_ui(window_input(Vec::new()), |ui| {
            pane(ui);
            width = ui.available_width();
        })
        .drop_without_applying_deltas();
        width
    }

    /// A frame of a 1200 × 800 window in `ctx`, so a click in one frame is felt in the next.
    fn frame(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
        let output = ctx.run_ui(window_input(events), |ui| app.show_panels(ui));
        let drawn = output.shapes.clone();
        output.drop_without_applying_deltas();
        text_of(&drawn)
    }

    /// The text the panels draw in a window `high` pixels tall: egui leaves what does not fit out,
    /// so a long list is only counted in a window with room for it.
    fn panels_in_window(app: &mut App, high: f32) -> Vec<String> {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, high),
            )),
            focused: true,
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| app.show_panels(ui));
        let drawn = output.shapes.clone();
        output.drop_without_applying_deltas();
        text_of(&drawn)
    }

    /// The input of a 1200 × 800 window that has the focus, so a `TextEdit` takes typed text.
    fn window_input(events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            focused: true,
            events,
            ..Default::default()
        }
    }

    /// A press of the primary button at `pos`.
    fn click_at(pos: egui::Pos2) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            pressed: true,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::default(),
        }
    }

    /// A press and a release at `pos`: egui counts a click only when both land on one widget.
    fn press_and_release(pos: egui::Pos2) -> Vec<egui::Event> {
        vec![
            click_at(pos),
            egui::Event::PointerButton {
                pos,
                pressed: false,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::default(),
            },
        ]
    }

    /// A press of Esc.
    fn esc() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// One frame of `pane` in `ctx` with `events` as its only input: the text it drew.
    fn frame_of(
        pane: impl FnMut(&mut egui::Ui),
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Vec<String> {
        let output = ctx.run_ui(window_input(events), pane);
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        text_of(&shapes)
    }

    /// Where `pane` draws `wanted` in `ctx`, in the same context as the frames around it.
    fn text_center(
        ctx: &egui::Context,
        mut pane: impl FnMut(&mut egui::Ui),
        wanted: &str,
    ) -> egui::Pos2 {
        let output = ctx.run_ui(window_input(Vec::new()), &mut pane);
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == wanted => {
                    Some(clipped.shape.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{wanted} is drawn"))
    }

    /// A child of whatever node the tree was asked about, with nothing to show beside it.
    fn item(name: &str) -> Item {
        Item {
            name: name.to_owned(),
            detail: String::new(),
        }
    }

    /// Connects the test app to `server` with its queries running in `database`.
    fn connect_to(app: &mut App, server: &str, database: &str) {
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.session.context = Some(DbKey {
            server_name: server.to_owned(),
            database: database.to_owned(),
        });
    }

    /// The database of `example.test` the test app runs its queries in.
    fn test_key(database: &str) -> DbKey {
        DbKey {
            server_name: "example.test".to_owned(),
            database: database.to_owned(),
        }
    }

    /// A `db_settings` that reads empty and takes no insert: the setting of every database is
    /// unknown and no default can be stored for it.
    fn store_that_takes_no_settings(store: &Store) {
        store
            .conn()
            .execute("DROP TABLE db_settings", [])
            .expect("db_settings gone");
        store
            .conn()
            .execute(
                "CREATE TABLE db_settings (server_name TEXT NOT NULL, \"database\" TEXT NOT NULL, \
                 confirm_writes INTEGER NOT NULL CHECK (confirm_writes = 42))",
                [],
            )
            .expect("db_settings back, refusing every insert");
    }

    /// Connects the test app from a saved profile of `environment` whose `read_only` is as given,
    /// with its queries running in `database`.
    fn connect_as(app: &mut App, environment: Environment, read_only: bool, database: &str) {
        app.connected = Some(profile(Some(1), "", "acerta", environment, read_only));
        connect_to(app, "example.test", database);
    }

    /// Ends the query the session is running, the way the DB thread does, and lets the app take it.
    fn finish_query(app: &mut App, events: &Sender<Event>) {
        events
            .send(Event::QueryDone {
                query_id: app.session.query_id,
                elapsed: Duration::from_millis(1),
                total_rows: 0,
            })
            .unwrap();
        app.drain_events();
    }

    /// The `Execute` the app sent: its script and whether it was allowed to write.
    fn sent_execute(sent: &Receiver<Command>) -> (String, bool) {
        match sent.try_recv() {
            Ok(Command::Execute {
                sql, allow_write, ..
            }) => (sql, allow_write),
            Ok(_) => panic!("a run sends Command::Execute"),
            Err(_) => panic!("the app sent nothing"),
        }
    }

    /// Whether nothing that runs a script is waiting on the channel; the tree's catalog asks are not
    /// runs, and a retired question may leave one of those behind.
    fn no_run_sent(sent: &Receiver<Command>) -> bool {
        sent.try_iter()
            .all(|command| !matches!(command, Command::Execute { .. } | Command::Explain { .. }))
    }

    /// The `Explore` the app sent, or a failure naming what it sent instead.
    fn sent_explore(sent: &Receiver<Command>) -> (u64, Node) {
        match sent.try_recv() {
            Ok(Command::Explore { request_id, node }) => (request_id, node),
            Ok(_) => panic!("the tree sends Command::Explore"),
            Err(_) => panic!("the tree sent nothing"),
        }
    }

    /// Whether `drawn` names `text`.
    fn names(drawn: &[String], text: &str) -> bool {
        drawn.iter().any(|shown| shown == text)
    }

    /// The colours `pane` fills a rectangle with.
    fn fills(pane: impl FnMut(&mut egui::Ui)) -> Vec<egui::Color32> {
        shapes(pane)
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => Some(rect.fill),
                _ => None,
            })
            .collect()
    }

    /// Whether `pane` shows `text`.
    fn shows(app: &mut App, text: &str) -> bool {
        texts(|ui| app.show_connections(ui))
            .iter()
            .any(|shown| shown == text)
    }

    // a run request while a query runs, or with nothing to run it on, would leave the worker
    // streaming two queries at once, or fail on the server instead of in the UI; the tabs of the
    // replaced query would then index a set the new one never has.
    #[test]
    fn a_query_starts_only_when_connected_and_idle() {
        let (mut app, sent, _events) = app_on_test_channels();

        app.run("SELECT 1".to_owned());
        assert!(sent.try_recv().is_err(), "not connected: nothing to run on");
        assert_eq!(app.session.status, Status::Idle);

        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.selected_set = 2;
        app.run("SELECT 1".to_owned());
        let command = sent
            .try_recv()
            .expect("connected and idle: the query goes out");
        let Command::Execute { query_id, sql, .. } = command else {
            panic!("a run request sends Command::Execute");
        };
        assert_eq!(query_id, 1);
        assert_eq!(sql, "SELECT 1");
        assert!(app.session.is_running());
        assert_eq!(app.selected_set, 0, "the tabs start over with the query");

        app.run("SELECT 2".to_owned());
        assert!(
            sent.try_recv().is_err(),
            "a running query is not interrupted"
        );
    }

    // a DB thread that is gone takes no command: dropping the command silently leaves the UI
    // Running forever, because run() already started the query.
    #[test]
    fn a_command_to_a_stopped_db_thread_fails_the_query() {
        let (mut app, sent, _events) = app_on_test_channels();
        drop(sent);

        connected_query(&mut app, "SELECT 1");
        assert!(matches!(app.session.status, Status::Failed(_)));
    }

    // the worker answers a whole query between two frames: draining one event per frame leaves
    // the grid, the tabs and the status line behind, or never catches up at all.
    #[test]
    fn one_drain_hands_over_every_queued_event() {
        let (mut app, _sent, events) = app_on_test_channels();
        let query_id = connected_query(&mut app, "SELECT a, b FROM t");

        events
            .send(Event::ResultStarted {
                query_id,
                set_index: 0,
                columns: columns(2),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(2, 3, "x"),
            })
            .unwrap();
        events
            .send(Event::QueryDone {
                query_id,
                elapsed: Duration::from_millis(1_500),
                total_rows: 3,
            })
            .unwrap();
        app.drain_events();

        assert_eq!(app.session.sets[0].row_count(), 3);
        assert_eq!(
            app.session.status,
            Status::Done {
                rows: 3,
                elapsed: Duration::from_millis(1_500)
            }
        );
    }

    // the cache is keyed by set index, so it belongs to the query: a new query whose first set
    // arrives before the app draws again would otherwise be drawn with the widths of the set it
    // replaced — a different column count misaligns every cell against the grid's own assert.
    #[test]
    fn a_new_query_drops_the_widths_of_the_one_it_replaces() {
        let (mut app, _sent, events) = app_on_test_channels();

        let first = connected_query(&mut app, "SELECT a, b, c FROM t");
        events
            .send(Event::ResultStarted {
                query_id: first,
                set_index: 0,
                columns: columns(3),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id: first,
                set_index: 0,
                rows: chunk(3, 5, "x"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert_eq!(app.widths[0].len(), 3);

        events
            .send(Event::QueryDone {
                query_id: first,
                elapsed: Duration::from_millis(1),
                total_rows: 5,
            })
            .unwrap();
        app.drain_events();

        let second = connected_query(&mut app, "SELECT a, b, c, d, e FROM u");
        events
            .send(Event::ResultStarted {
                query_id: second,
                set_index: 0,
                columns: columns(5),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id: second,
                set_index: 0,
                rows: chunk(5, 1, "y"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert_eq!(app.widths[0].len(), 5, "the new set is sampled on its own");
    }

    // widths are sampled once per set: resampling as more rows stream in makes the columns jump
    // under the cursor, and sampling a set without rows fixes its widths before its content is known.
    #[test]
    fn a_set_is_sampled_once_and_only_once_it_has_rows() {
        let (mut app, _sent, events) = app_on_test_channels();
        let query_id = connected_query(&mut app, "SELECT a FROM t");

        events
            .send(Event::ResultStarted {
                query_id,
                set_index: 0,
                columns: columns(1),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert!(app.widths[0].is_empty(), "no rows yet: nothing sampled");

        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(1, 4, "value"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        let sampled = app.widths[0].clone();
        assert_eq!(sampled.len(), 1);

        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(1, 9, "a much wider value than before"),
            })
            .unwrap();
        app.drain_events();
        app.ensure_widths(0, CHAR_WIDTH);
        assert_eq!(
            app.widths[0], sampled,
            "the set keeps the widths it was sampled at"
        );
    }

    // the status line is what tells the user what a query cost: the card asks for two decimals
    // of seconds, and a running count that keeps growing.
    #[test]
    fn the_status_line_counts_rows_and_shows_two_decimal_seconds() {
        assert_eq!(status_text(&Status::Idle), None);
        assert_eq!(
            status_text(&Status::Running { rows: 7 }).as_deref(),
            Some("7 rows…")
        );
        assert_eq!(
            status_text(&Status::Done {
                rows: 10,
                elapsed: Duration::from_millis(1_500),
            })
            .as_deref(),
            Some("10 rows in 1.50 s")
        );
        assert_eq!(
            status_text(&Status::Failed("Incorrect syntax near 'SELCT'.".to_owned())).as_deref(),
            Some("Incorrect syntax near 'SELCT'.")
        );
    }

    // the DB thread ends on `Shutdown`, not by itself: without it on exit the thread, and the
    // connection it holds, outlive the window.
    #[test]
    fn on_exit_ends_the_db_thread() {
        let ctx = egui::Context::default();
        let worker = worker::spawn({
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        });
        let mut app = App::with_worker(
            worker,
            Some(Store::open_in_memory().expect("in memory store")),
            None,
        );

        eframe::App::on_exit(&mut app, None);

        let deadline = Instant::now() + Duration::from_secs(5);
        while app.worker.commands.send(Command::Disconnect).is_ok() {
            if Instant::now() >= deadline {
                panic!("the DB thread still takes commands after on_exit");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    // a store file that cannot be opened must not stop the app: it works on an in-memory store and
    // says in red that nothing is saved; a store that opened has nothing to warn about.
    #[test]
    fn a_store_that_cannot_be_opened_falls_back_to_memory_and_says_so() {
        let (fallback, error) = open_store(|| Err(StoreError::NoDataDir));
        assert!(fallback.is_some(), "the app still has a store to work in");
        assert_eq!(error.as_deref(), Some(NOT_SAVED));

        let (opened, error) = open_store(Store::open_in_memory);
        assert!(opened.is_some());
        assert_eq!(error, None, "no warning when the store opened as asked");
    }

    // profiles already in the store have to meet the user at startup: without that read the list
    // stays empty until something is saved.
    #[test]
    fn a_saved_profile_is_listed_when_the_app_starts() {
        let store = Store::open_in_memory().expect("in memory store");
        store
            .save_profile(&profile(
                None,
                "clients",
                "acerta",
                Environment::Acceptance,
                true,
            ))
            .expect("saved before the app");

        let (mut app, _sent, _events) = app_on_channels(Some(store), None);

        assert!(shows(&mut app, "acerta"));
    }

    // a query the history never saw is gone from the panel the moment its grid is replaced: the
    // run that streams the rows has to file the sql under the database the server named.
    #[test]
    fn a_run_records_the_query_for_its_database() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.session.context = Some(DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        });

        app.run("SELECT 1".to_owned());

        let key = app
            .session
            .context
            .as_ref()
            .expect("the context of the run");
        let entries = store(&app).history(key, "", 10).expect("history");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].sql, "SELECT 1");
    }

    // a query run before the worker reported which database it is in has no database to belong
    // to: recording it anyway files it under a name no other query of that server shares.
    #[test]
    fn a_run_without_a_context_records_nothing() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());

        app.run("SELECT 1".to_owned());

        let rows: i64 = store(&app)
            .conn()
            .query_row("SELECT count(*) FROM history", [], |row| row.get(0))
            .expect("history count");
        assert_eq!(rows, 0);
    }

    // a query whose history could not be written has to say so: silently losing entries is how the
    // panel starts missing queries the user ran.
    #[test]
    fn a_query_that_cannot_be_recorded_says_so_and_still_runs() {
        let (mut app, sent, _events) = app_on_test_channels();
        store(&app)
            .conn()
            .execute("DROP TABLE history", [])
            .expect("history gone");
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.session.context = Some(DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        });

        app.run("SELECT 1".to_owned());

        assert!(
            app.history_error
                .as_deref()
                .is_some_and(|error| error.starts_with("history is not saved: ")),
            "{:?}",
            app.history_error
        );
        assert!(
            texts(|ui| app.show_status(ui))
                .iter()
                .any(|text| text.starts_with("history is not saved: "))
        );
        assert!(sent.try_recv().is_ok(), "the query still runs");
    }

    // the profile's read_only is what gates every query, and the app must not hold the password
    // of a connection it did not make: the worker gets the configuration, the bar gets the profile.
    #[test]
    fn connecting_a_profile_sends_its_configuration_and_keeps_no_password() {
        let (mut app, sent, _events) = app_on_test_channels();
        // id None: the profile was never saved, so there is no keychain entry to read and the
        // connection opens with an empty password.
        let typed = profile(None, "clients", "acerta", Environment::Acceptance, true);
        let typed = Profile {
            cfg: ConnConfig {
                password: "secret".to_owned(),
                ..typed.cfg
            },
            ..typed
        };

        app.apply_action(ProfileAction::Connect(typed.clone()));

        let Command::Connect(cfg) = sent.try_recv().expect("Connect sends Command::Connect") else {
            panic!("the manager's Connect asks the worker to connect");
        };
        assert_eq!(
            cfg,
            ConnConfig {
                password: String::new(),
                ..typed.cfg.clone()
            },
            "host, port, database, user and read_only go to the worker as the profile has them"
        );

        let mut kept = typed.clone();
        kept.cfg.password.clear();
        assert_eq!(
            app.connected,
            Some(kept),
            "the connected profile keeps no password"
        );
    }

    // a saved profile's password lives in the keychain: connecting with an empty one cannot open
    // the connection the user saved; a profile whose entry is gone connects with nothing.
    #[test]
    fn connecting_a_saved_profile_takes_its_password_from_the_keychain() {
        let (mut app, sent, _events) = app_on_test_channels();
        seed_password(701, "secret");

        app.apply_action(ProfileAction::Connect(profile(
            Some(701),
            "clients",
            "acerta",
            Environment::Production,
            true,
        )));
        let Command::Connect(cfg) = sent.try_recv().expect("Connect sends Command::Connect") else {
            panic!("the manager's Connect asks the worker to connect");
        };
        assert_eq!(
            cfg.password, "secret",
            "the keychain entry opens the connection"
        );
        assert_eq!(
            app.connected
                .as_ref()
                .expect("the bar names the profile")
                .cfg
                .password,
            "",
            "the app itself keeps no password"
        );

        app.apply_action(ProfileAction::Connect(profile(
            Some(702),
            "clients",
            "spare",
            Environment::Production,
            true,
        )));
        let Command::Connect(cfg) = sent.try_recv().expect("the second attempt goes out") else {
            panic!("the manager's Connect asks the worker to connect");
        };
        assert_eq!(
            cfg.password, "",
            "a profile without a keychain entry has no password"
        );
    }

    // a keychain that cannot be read must not open a connection without a password: the worker
    // would fail on the server and the user would not know the password was the reason.
    #[test]
    fn a_keychain_that_fails_shows_the_reason_and_connects_nothing() {
        let (mut app, sent, _events) = app_on_test_channels();
        BROKEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(703);

        app.apply_action(ProfileAction::Connect(profile(
            Some(703),
            "clients",
            "acerta",
            Environment::Production,
            true,
        )));

        assert!(
            sent.try_recv().is_err(),
            "nothing goes out when the password could not be read"
        );
        assert_eq!(
            app.connected, None,
            "a failed attempt leaves no open profile"
        );
        assert!(shows(&mut app, "keychain: cannot unlock the keychain"));
    }

    // the manager is the only place a connect failure is shown while no connection is open, and
    // the profile of the attempt that failed must not stay behind for a later bar.
    #[test]
    fn a_connect_failure_shows_in_the_manager_and_a_connect_clears_it() {
        let (mut app, _sent, events) = app_on_test_channels();
        app.apply_action(ProfileAction::Connect(profile(
            None,
            "clients",
            "acerta",
            Environment::Acceptance,
            true,
        )));

        events
            .send(Event::ConnectFailed {
                message: "tcp connect failed".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert_eq!(
            app.connected, None,
            "a failed attempt leaves no open profile"
        );
        assert!(
            shows(&mut app, "tcp connect failed"),
            "the failure is shown where the connection was asked for"
        );

        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert!(
            !shows(&mut app, "tcp connect failed"),
            "an open connection retires the failure of the attempt before it"
        );
    }

    // the bar belongs to the open connection: after a Disconnect it names no profile any more,
    // and the list the user reopens starts without the failure of a connection that has closed.
    #[test]
    fn disconnecting_retires_the_connected_profile_and_the_failure_before_it() {
        let (mut app, _sent, events) = app_on_test_channels();
        app.apply_action(ProfileAction::Connect(profile(
            None,
            "clients",
            "acerta",
            Environment::Acceptance,
            true,
        )));
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert!(app.connected.is_some(), "an open connection has a profile");

        app.profiles
            .set_error(Some("tcp connect failed".to_owned()));
        events.send(Event::Disconnected).unwrap();
        app.drain_events();

        assert_eq!(
            app.connected, None,
            "the bar has no profile once the connection closed"
        );
        assert!(
            !shows(&mut app, "tcp connect failed"),
            "the reopened list starts clean"
        );
    }

    // the bar is the warning a live server carries: without the profile line the user cannot see
    // which environment they are on, nor that the connection cannot write.
    #[test]
    fn the_bar_names_the_connected_profile_and_its_read_only_state() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.connected = Some(profile(
            Some(1),
            "clients",
            "acerta",
            Environment::Acceptance,
            true,
        ));

        let drawn = texts(|ui| app.show_connection(ui));
        assert!(
            drawn.iter().any(|text| text == "clients / acerta · acc"),
            "{drawn:?}"
        );
        assert!(drawn.iter().any(|text| text == "READ ONLY"), "{drawn:?}");
    }

    // the badge's point is to be absent on a writable connection, and a profile without a folder
    // must not be drawn as " / name".
    #[test]
    fn a_writable_profile_without_a_folder_is_named_without_the_badge() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.connected = Some(profile(None, "", "acerta", Environment::Acceptance, false));

        let drawn = texts(|ui| app.show_connection(ui));
        assert!(drawn.iter().any(|text| text == "acerta · acc"), "{drawn:?}");
        assert!(
            !drawn.iter().any(|text| text == "READ ONLY"),
            "a writable connection carries no badge"
        );
        assert!(
            drawn.iter().any(|text| text == "Microsoft SQL Server 2022"),
            "{drawn:?}"
        );
        assert!(drawn.iter().any(|text| text == "Disconnect"), "{drawn:?}");
    }

    // the colour is the warning before a live server: a bar filled with the panel colour instead
    // of the environment's hides which connection is open.
    #[test]
    fn the_bar_is_filled_with_the_environment_colour_of_the_connected_profile() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        app.connected = Some(profile(None, "", "acerta", Environment::Production, true));

        assert!(
            fills(|ui| app.show_connection(ui))
                .contains(&environment_color(Environment::Production)),
            "the bar wears the colour of the connected profile's environment"
        );
    }

    // black on the light test yellow, white on the prod red: an inverted choice makes the bar
    // unreadable exactly where it matters.
    #[test]
    fn the_bar_text_is_dark_on_the_light_environments_and_light_on_the_dark_ones() {
        for environment in [
            Environment::Local,
            Environment::Test,
            Environment::Acceptance,
        ] {
            assert_eq!(
                bar_text(environment_color(environment)),
                egui::Color32::BLACK,
                "{environment:?}"
            );
        }
        for environment in [Environment::Dev, Environment::Production] {
            assert_eq!(
                bar_text(environment_color(environment)),
                egui::Color32::WHITE,
                "{environment:?}"
            );
        }
    }

    // a Save that writes no row, or writes it without telling the list, loses the connection the
    // user just filled in.
    #[test]
    fn saving_a_profile_writes_its_row_and_lists_it_again() {
        let (mut app, _sent, _events) = app_on_test_channels();

        app.apply_action(ProfileAction::Save {
            profile: profile(Some(711), "clients", "acerta", Environment::Test, true),
            password: None,
        });

        let names: Vec<String> = store(&app)
            .profiles()
            .expect("profiles")
            .iter()
            .map(|saved| saved.name.clone())
            .collect();
        assert!(names.iter().any(|name| name == "acerta"), "{names:?}");
        assert!(
            shows(&mut app, "acerta"),
            "the list shows it without a restart"
        );
    }

    // a Save that typed a password has to put it where the next Connect reads it, and a Save that
    // typed none must not write an empty one over the stored password.
    #[test]
    fn saving_a_profile_with_a_password_writes_it_and_a_blank_field_leaves_it_alone() {
        let (mut app, _sent, _events) = app_on_test_channels();

        app.apply_action(ProfileAction::Save {
            profile: profile(Some(721), "clients", "typed", Environment::Test, true),
            password: Some("secret".to_owned()),
        });
        assert_eq!(stored_password(721).as_deref(), Some("secret"));

        app.apply_action(ProfileAction::Save {
            profile: profile(Some(722), "clients", "kept", Environment::Test, true),
            password: None,
        });
        assert_eq!(
            stored_password(722),
            None,
            "an untouched password field writes nothing"
        );
    }

    // a profile row that was written but whose password was refused has to say so: the user else
    // thinks the connection is saved and the next Connect opens it with no password.
    #[test]
    fn a_keychain_that_refuses_a_password_says_so_and_keeps_the_profile() {
        let (mut app, _sent, _events) = app_on_test_channels();
        BROKEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(731);

        app.apply_action(ProfileAction::Save {
            profile: profile(Some(731), "clients", "acerta", Environment::Test, true),
            password: Some("secret".to_owned()),
        });

        assert_eq!(
            stored_password(731),
            None,
            "the refused password is not stored"
        );
        assert!(
            shows(&mut app, "acerta"),
            "the profile itself is saved and listed"
        );
        assert!(shows(&mut app, "keychain: cannot unlock the keychain"));
    }

    // an app with no store can save nothing: the manager has to say why the profile the user
    // filled in did not appear, for a save and for a delete alike.
    #[test]
    fn saving_without_a_store_says_why_nothing_is_saved() {
        let (mut app, _sent, _events) = app_on_channels(None, Some(NOT_SAVED.to_owned()));

        app.apply_action(ProfileAction::Save {
            profile: profile(None, "", "acerta", Environment::Test, true),
            password: None,
        });
        assert!(shows(&mut app, NOT_SAVED));

        app.apply_action(ProfileAction::Delete(1));
        assert!(shows(&mut app, NOT_SAVED));
    }

    // an in-memory store numbers its profiles from 1 again: writing a password there would land on
    // the keychain account of the profile with that id in the store on disk.
    #[test]
    fn a_fallback_store_leaves_the_keychain_of_the_real_store_alone() {
        let (mut app, _sent, _events) = app_on_channels(
            Some(Store::open_in_memory().expect("in memory store")),
            Some(NOT_SAVED.to_owned()),
        );
        seed_password(1, "the real password");

        app.apply_action(ProfileAction::Save {
            profile: profile(None, "", "acerta", Environment::Test, true),
            password: Some("typed".to_owned()),
        });

        assert_eq!(
            stored_password(1).as_deref(),
            Some("the real password"),
            "the entry of the store on disk is untouched"
        );
        assert!(shows(&mut app, PASSWORD_NOT_TOUCHED));
    }

    // a Delete that leaves the row behind keeps offering a connection the user removed, and a
    // Delete that leaves the password behind keeps a secret nothing will read again.
    #[test]
    fn deleting_a_profile_removes_its_row_and_its_password() {
        let (mut app, _sent, _events) = app_on_test_channels();
        seed_password(741, "secret");
        app.apply_action(ProfileAction::Save {
            profile: profile(Some(741), "", "acerta", Environment::Test, true),
            password: None,
        });
        assert!(shows(&mut app, "acerta"));

        app.apply_action(ProfileAction::Delete(741));

        let names: Vec<String> = store(&app)
            .profiles()
            .expect("profiles")
            .iter()
            .map(|saved| saved.name.clone())
            .collect();
        assert!(!names.iter().any(|name| name == "acerta"), "{names:?}");
        assert_eq!(stored_password(741), None, "the entry goes with the row");
        assert!(!shows(&mut app, "acerta"), "the list shows the row is gone");
    }

    // the tree's answers are not query events: an `Explored` the tree never saw leaves its branch
    // on "loading…" forever, and one it did see would otherwise be asked again every frame.
    #[test]
    fn an_explored_answer_fills_the_tree_and_is_not_asked_again() {
        let (mut app, sent, events) = app_on_test_channels();
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (request_id, node) = sent_explore(&sent);
        assert_eq!(
            node,
            Node::Databases,
            "a connection starts at its databases"
        );

        events
            .send(Event::Explored {
                request_id,
                node,
                items: vec![item("reporting")],
            })
            .unwrap();
        app.drain_events();

        assert!(names(&texts(|ui| app.show_panels(ui)), "reporting"));
        assert!(
            sent.try_recv().is_err(),
            "a node that was answered is not asked for again"
        );
    }

    // the tree is loaded from one server: after a disconnect its databases belong to nothing, and
    // a reconnect that reuses the old cache shows objects the user can no longer query.
    #[test]
    fn a_new_connection_starts_the_tree_over_and_a_disconnect_empties_it() {
        let (mut app, sent, events) = app_on_test_channels();
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (request_id, node) = sent_explore(&sent);
        events
            .send(Event::Explored {
                request_id,
                node,
                items: vec![item("reporting")],
            })
            .unwrap();
        app.drain_events();
        assert!(names(&texts(|ui| app.show_panels(ui)), "reporting"));

        events.send(Event::Disconnected).unwrap();
        app.drain_events();
        assert!(
            texts(|ui| app.show_panels(ui)).is_empty(),
            "without a connection there is no tree to draw"
        );

        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (request_id, node) = sent_explore(&sent);
        assert_eq!(node, Node::Databases, "the new server is listed again");
        assert_eq!(request_id, 1, "the old request is not still pending");
        assert!(
            !names(&texts(|ui| app.show_panels(ui)), "reporting"),
            "the previous server's databases are gone"
        );
    }

    // a connection can open while the answers of the one before it are still on their way: without
    // the reset on `Connected`, the tree keeps drawing the server the user left.
    #[test]
    fn a_second_connection_starts_the_tree_over_without_a_disconnect() {
        let (mut app, sent, events) = app_on_test_channels();
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (request_id, node) = sent_explore(&sent);
        events
            .send(Event::Explored {
                request_id,
                node,
                items: vec![item("reporting")],
            })
            .unwrap();
        app.drain_events();
        assert!(names(&texts(|ui| app.show_panels(ui)), "reporting"));

        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2025".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (request_id, node) = sent_explore(&sent);
        assert_eq!(node, Node::Databases, "the new server is listed again");
        assert_eq!(request_id, 1, "the old request is not still pending");

        let drawn = texts(|ui| app.show_panels(ui));
        assert!(
            !names(&drawn, "reporting"),
            "the previous server's databases are gone"
        );
        assert!(
            names(&drawn, "loading…"),
            "the tree waits for the answer it just asked for"
        );
    }

    // an answer to a request of a connection that has closed can arrive late: taken into the tree
    // it puts back objects of a server the user is no longer on.
    #[test]
    fn a_late_answer_after_a_disconnect_is_not_taken_into_the_tree() {
        let (mut app, sent, events) = app_on_test_channels();
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (request_id, node) = sent_explore(&sent);

        events.send(Event::Disconnected).unwrap();
        app.drain_events();
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let (awaited, _) = sent_explore(&sent);

        events
            .send(Event::Explored {
                request_id,
                node,
                items: vec![item("reporting")],
            })
            .unwrap();
        app.drain_events();
        let drawn = texts(|ui| app.show_panels(ui));
        assert!(
            !names(&drawn, "reporting"),
            "the answer of the closed connection is dropped"
        );
        assert!(
            names(&drawn, "loading…"),
            "the tree still waits for the request it made itself"
        );

        events
            .send(Event::Explored {
                request_id: awaited,
                node: Node::Databases,
                items: vec![item("current")],
            })
            .unwrap();
        app.drain_events();
        assert!(names(&texts(|ui| app.show_panels(ui)), "current"));
    }

    // the log belongs to the database queries run in: after a switch the panel would still list
    // the queries of the database the user left, and re-running one writes it into the new one.
    #[test]
    fn a_context_change_reloads_the_log_for_the_new_database() {
        let (mut app, _sent, events) = app_on_test_channels();
        let master = DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        };
        let reporting = DbKey {
            server_name: "example.test".to_owned(),
            database: "reporting".to_owned(),
        };
        store(&app).record_query(&master, "SELECT 1", 1).unwrap();
        store(&app).record_query(&reporting, "SELECT 2", 2).unwrap();
        connect_to(&mut app, "example.test", "master");

        events.send(Event::ContextChanged(reporting)).unwrap();
        app.drain_events();

        let drawn = texts(|ui| app.show_panels(ui));
        assert!(names(&drawn, "SELECT 2"), "{drawn:?}");
        assert!(
            !names(&drawn, "SELECT 1"),
            "the log of the database that was left is gone"
        );
    }

    // the starred tables are read per server: without a reload when the connection names itself,
    // the ★ Favorites branch stays empty until the app restarts.
    #[test]
    fn a_context_change_brings_back_the_starred_tables_of_the_server() {
        let (mut app, _sent, events) = app_on_test_channels();
        store(&app)
            .set_favorite_table(
                &DbKey {
                    server_name: "example.test".to_owned(),
                    database: "reporting".to_owned(),
                },
                &TableRef {
                    schema: "dbo".to_owned(),
                    name: "Invoice".to_owned(),
                },
                true,
            )
            .unwrap();

        events
            .send(Event::ContextChanged(DbKey {
                server_name: "example.test".to_owned(),
                database: "reporting".to_owned(),
            }))
            .unwrap();
        app.drain_events();

        assert_eq!(
            app.favorites.get("reporting").map(|tables| tables
                .iter()
                .map(|table| table.name.as_str())
                .collect::<Vec<_>>()),
            Some(vec!["Invoice"]),
            "the tree draws from what the store holds for this server"
        );
    }

    // a star belongs to the server the connection is on and to the database the tree names, which
    // need not be the one queries run in; without reading the stars back, the row loses its ★.
    #[test]
    fn starring_a_table_writes_it_under_the_connected_server_and_shows_it_again() {
        let (mut app, _sent, _events) = app_on_test_channels();
        connect_to(&mut app, "example.test", "master");
        let table = TableRef {
            schema: "dbo".to_owned(),
            name: "Invoice".to_owned(),
        };

        app.apply_explorer_action(ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: table.clone(),
        });

        let starred = store(&app).favorite_tables("example.test").unwrap();
        assert_eq!(
            starred.get("reporting"),
            Some(&vec![table.clone()]),
            "the star is written under the connected server, in the database the tree names"
        );
        assert_eq!(
            app.favorites, starred,
            "the tree draws from what the store now holds"
        );

        app.apply_explorer_action(ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table,
        });
        assert!(
            app.favorites.is_empty(),
            "the second toggle removes the star"
        );
        assert!(
            store(&app)
                .favorite_tables("example.test")
                .unwrap()
                .is_empty(),
            "and the store forgets it"
        );
    }

    // a database switch that failed leaves the queries running in the database the user was in:
    // without the reason in the status line, in red, the switch reads as if it worked.
    #[test]
    fn a_failed_database_switch_shows_in_the_status_line_in_red() {
        let (mut app, _sent, events) = app_on_test_channels();
        events
            .send(Event::UseFailed {
                database: "reporting".to_owned(),
                message: "Cannot alter the database 'reporting'.".to_owned(),
            })
            .unwrap();
        app.drain_events();

        let drawn = colored(|ui| app.show_status(ui));
        let failure = (
            "cannot use reporting: Cannot alter the database 'reporting'.".to_owned(),
            egui::Visuals::light().error_fg_color,
        );
        assert!(drawn.contains(&failure), "{drawn:?}");

        events
            .send(Event::ContextChanged(DbKey {
                server_name: "example.test".to_owned(),
                database: "reporting".to_owned(),
            }))
            .unwrap();
        app.drain_events();
        assert!(
            !colored(|ui| app.show_status(ui)).contains(&failure),
            "the switch that worked retires the failure before it"
        );
    }

    // the tree and the log frame the editor instead of eating it: their widths are what the card
    // asks for, and neither is drawn while no connection has anything to show.
    #[test]
    fn the_panels_belong_to_the_connection_and_take_their_widths() {
        let (mut app, _sent, _events) = app_on_test_channels();
        let drawn = texts(|ui| app.show_panels(ui));
        assert!(
            !names(&drawn, "filter objects") && !names(&drawn, "filter queries"),
            "no connection: no tree and no log"
        );

        connect_to(&mut app, "example.test", "master");
        let drawn = texts(|ui| app.show_panels(ui));
        assert!(names(&drawn, "filter objects"), "{drawn:?}");
        assert!(names(&drawn, "filter queries"), "{drawn:?}");
        let middle = middle_width(|ui| app.show_panels(ui));
        assert!(
            (middle - (1200.0 - EXPLORER_WIDTH - HISTORY_WIDTH)).abs() <= 2.0,
            "the two panels leave {middle} px of the 1200 px window to the editor"
        );
    }

    // a row of the log loads its SQL on a click and runs it on a double click: a Run that only
    // filled the editor leaves the user clicking again, and without the editor the query they are
    // watching has no text above it.
    #[test]
    fn a_history_row_loads_its_sql_and_a_double_click_runs_it() {
        let (mut app, sent, _events) = app_on_test_channels();
        connect_to(&mut app, "example.test", "master");

        app.apply_history_action(HistoryAction::Load("SELECT 1".to_owned()));
        assert_eq!(app.editor.text, "SELECT 1");
        assert!(sent.try_recv().is_err(), "a load runs nothing");

        app.apply_history_action(HistoryAction::Run("SELECT 2".to_owned()));
        assert_eq!(app.editor.text, "SELECT 2");
        let Command::Execute { query_id, sql, .. } =
            sent.try_recv().expect("a run goes to the worker")
        else {
            panic!("HistoryAction::Run starts a query");
        };
        assert_eq!(
            query_id, app.session.query_id,
            "the worker answers under the id the session counts"
        );
        assert_eq!(sql, "SELECT 2");
    }

    // a star or a delete that never reaches the store comes back next frame, and one that reaches
    // it without the list being read back keeps showing the row as it was.
    #[test]
    fn starring_or_deleting_a_history_entry_writes_the_store_and_redraws_the_list() {
        let (mut app, _sent, _events) = app_on_test_channels();
        let key = DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        };
        store(&app).record_query(&key, "SELECT 1", 1).unwrap();
        store(&app).record_query(&key, "SELECT 2", 2).unwrap();
        connect_to(&mut app, "example.test", "master");
        let entries = store(&app).history(&key, "", HISTORY_LIMIT).unwrap();
        let id = entries
            .iter()
            .find(|entry| entry.sql == "SELECT 1")
            .unwrap()
            .id;

        app.apply_history_action(HistoryAction::SetFavorite { id, favorite: true });
        assert!(
            store(&app).history(&key, "", HISTORY_LIMIT).unwrap()[0].favorite,
            "the starred entry is first, so the store shows the star"
        );
        assert!(
            names(&texts(|ui| app.show_panels(ui)), "★"),
            "the row shows its star"
        );

        app.apply_history_action(HistoryAction::Delete(id));
        assert_eq!(
            store(&app).history(&key, "", HISTORY_LIMIT).unwrap().len(),
            1,
            "the row is gone from the store"
        );
        let drawn = texts(|ui| app.show_panels(ui));
        assert!(!names(&drawn, "SELECT 1"), "and from the list");
    }

    // the filter box belongs to the panel but the list comes from the store: a filter that never
    // reaches the query leaves every query on screen while the user thinks they narrowed the list.
    #[test]
    fn typing_in_the_history_filter_narrows_the_list() {
        let (mut app, _sent, events) = app_on_test_channels();
        let key = DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        };
        store(&app).record_query(&key, "SELECT 1", 1).unwrap();
        store(&app)
            .record_query(&key, "SELECT 2 FROM invoices", 2)
            .unwrap();
        connect_to(&mut app, "example.test", "master");
        events.send(Event::ContextChanged(key)).unwrap();
        app.drain_events();

        let ctx = egui::Context::default();
        let filter = text_center(&ctx, |ui| app.show_panels(ui), "filter queries");
        frame(&mut app, &ctx, vec![click_at(filter)]);
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::Text("invoices".to_owned())],
        );
        let drawn = frame(&mut app, &ctx, Vec::new());

        assert!(names(&drawn, "SELECT 2 FROM invoices"), "{drawn:?}");
        assert!(!names(&drawn, "SELECT 1"), "the filter reaches the store");
    }

    // a star, a query or a delete the store refuses has to say so where the user looks: losing one
    // silently is how the log starts missing entries nobody can explain.
    #[test]
    fn a_panel_that_cannot_write_the_store_says_so_in_the_status_line() {
        let (mut app, _sent, _events) = app_on_test_channels();
        store(&app)
            .conn()
            .execute(
                "ALTER TABLE favorite_tables RENAME TO gone_favorite_tables",
                [],
            )
            .unwrap();
        store(&app)
            .conn()
            .execute("ALTER TABLE history RENAME TO gone_history", [])
            .unwrap();
        connect_to(&mut app, "example.test", "master");

        app.apply_explorer_action(ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: TableRef {
                schema: "dbo".to_owned(),
                name: "Invoice".to_owned(),
            },
        });
        assert!(
            texts(|ui| app.show_status(ui))
                .iter()
                .any(|text| text.starts_with("favorites are not saved: ")),
            "the star the store refused reaches the status line"
        );

        app.apply_history_action(HistoryAction::SetFavorite {
            id: 1,
            favorite: true,
        });
        assert!(
            texts(|ui| app.show_status(ui))
                .iter()
                .any(|text| text.starts_with("the query is not starred: ")),
            "the star the store refused reaches the status line"
        );

        app.apply_history_action(HistoryAction::Delete(1));
        assert!(
            texts(|ui| app.show_status(ui))
                .iter()
                .any(|text| text.starts_with("the query is not deleted: ")),
            "the delete the store refused reaches the status line"
        );
    }

    // a switch whose lists could not be read says so where the user looks, and stops saying it once
    // the store answers again: a red line that never leaves reads as if nothing worked.
    #[test]
    fn a_panel_that_cannot_read_the_store_says_so_until_the_store_answers_again() {
        let (mut app, _sent, events) = app_on_test_channels();
        store(&app)
            .conn()
            .execute("ALTER TABLE history RENAME TO gone_history", [])
            .unwrap();
        store(&app)
            .conn()
            .execute(
                "ALTER TABLE favorite_tables RENAME TO gone_favorite_tables",
                [],
            )
            .unwrap();
        let key = DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        };

        events.send(Event::ContextChanged(key.clone())).unwrap();
        app.drain_events();
        let drawn = texts(|ui| app.show_status(ui));
        for prefix in ["history is not shown: ", "favorites are not shown: "] {
            assert!(
                drawn.iter().any(|text| text.starts_with(prefix)),
                "{prefix} in {drawn:?}"
            );
        }

        store(&app)
            .conn()
            .execute("ALTER TABLE gone_history RENAME TO history", [])
            .unwrap();
        store(&app)
            .conn()
            .execute(
                "ALTER TABLE gone_favorite_tables RENAME TO favorite_tables",
                [],
            )
            .unwrap();
        events.send(Event::ContextChanged(key)).unwrap();
        app.drain_events();
        let drawn = texts(|ui| app.show_status(ui));
        for prefix in ["history is not shown: ", "favorites are not shown: "] {
            assert!(
                !drawn.iter().any(|text| text.starts_with(prefix)),
                "{prefix} still in {drawn:?}"
            );
        }
    }

    // a star clicked before the connection named its database has no server to star it on: writing
    // it under an empty name files it where no reload will ever look.
    #[test]
    fn a_star_without_a_context_writes_nothing() {
        let (mut app, _sent, _events) = app_on_test_channels();
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());

        app.apply_explorer_action(ExplorerAction::ToggleFavorite {
            database: "reporting".to_owned(),
            table: TableRef {
                schema: "dbo".to_owned(),
                name: "Invoice".to_owned(),
            },
        });

        let rows: i64 = store(&app)
            .conn()
            .query_row("SELECT count(*) FROM favorite_tables", [], |row| row.get(0))
            .expect("favorite table count");
        assert_eq!(rows, 0, "no server named: no star written");
        assert!(app.favorites.is_empty(), "and none shown");
    }

    // every node below the databases is asked for by the tree, not by the app: a command the tree
    // asks for and the app drops leaves that branch on "loading…" for the whole connection.
    #[test]
    fn a_tree_command_goes_to_the_worker() {
        let (mut app, sent, _events) = app_on_test_channels();
        connect_to(&mut app, "example.test", "master");

        app.apply_explorer_action(ExplorerAction::Send(Command::Explore {
            request_id: 7,
            node: Node::Schemas {
                database: "reporting".to_owned(),
            },
        }));

        let Command::Explore { request_id, node } =
            sent.try_recv().expect("the tree's command goes out")
        else {
            panic!("ExplorerAction::Send asks the worker");
        };
        assert_eq!(request_id, 7);
        assert_eq!(
            node,
            Node::Schemas {
                database: "reporting".to_owned()
            }
        );
    }

    // the tree's "SELECT top 1000" is the shortest way to a first query: an inserted statement that
    // is dropped leaves the user with an empty editor after clicking a table.
    #[test]
    fn a_tree_select_lands_in_the_editor() {
        let (mut app, _sent, _events) = app_on_test_channels();

        app.apply_explorer_action(ExplorerAction::InsertSql(
            "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice];".to_owned(),
        ));

        assert_eq!(
            app.editor.text,
            "SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice];"
        );
    }

    // the log is where the next re-run comes from: without a read after the store took the query, it
    // only shows up after a database switch or an edit of the filter.
    #[test]
    fn a_run_shows_up_in_the_log_it_just_wrote() {
        let (mut app, _sent, _events) = app_on_test_channels();
        connect_to(&mut app, "example.test", "master");

        app.run("SELECT 123".to_owned());

        assert!(names(&texts(|ui| app.show_panels(ui)), "SELECT 123"));
    }

    // the log asks the store for a fixed number of queries: fewer and the user loses the older ones
    // with no way to reach them, more and every switch pays for rows nobody scrolls to.
    #[test]
    fn the_log_lists_the_last_five_hundred_queries() {
        let (mut app, _sent, events) = app_on_test_channels();
        let key = DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        };
        for index in 0..=500 {
            store(&app)
                .record_query(&key, &format!("SELECT {index}"), index as i64)
                .unwrap();
        }
        connect_to(&mut app, "example.test", "master");
        events.send(Event::ContextChanged(key)).unwrap();
        app.drain_events();

        let drawn = panels_in_window(&mut app, 20_000.0);
        assert_eq!(
            drawn.iter().filter(|text| **text == "☆").count(),
            500,
            "one row per query the store gave back"
        );
    }

    // a red "cannot use …" belongs to the connection that failed: after a reconnect or a disconnect
    // it describes a server the user is no longer on.
    #[test]
    fn a_failed_database_switch_is_retired_by_a_reconnect_and_a_disconnect() {
        let (mut app, _sent, events) = app_on_test_channels();
        let failed = |app: &App| {
            texts(|ui| app.show_status(ui))
                .iter()
                .any(|text| text.starts_with("cannot use reporting: "))
        };
        let refusal = || Event::UseFailed {
            database: "reporting".to_owned(),
            message: "Cannot alter the database 'reporting'.".to_owned(),
        };

        events.send(refusal()).unwrap();
        app.drain_events();
        assert!(failed(&app), "the failure is on the status line");

        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2022".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert!(!failed(&app), "a new connection retires it");

        events.send(refusal()).unwrap();
        app.drain_events();
        assert!(failed(&app), "and a new failure is shown again");

        events.send(Event::Disconnected).unwrap();
        app.drain_events();
        assert!(!failed(&app), "a closed connection retires it");
    }

    // the override is spent by the run it was asked for: a toggle that stayed on would let every
    // later script of that connection write, after the user said yes to one.
    #[test]
    fn the_override_toggle_asks_once_and_sends_allow_write_for_that_run_only() {
        let (mut app, sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Acceptance, true, "reporting");
        app.override_on = true;

        app.run("INSERT INTO t VALUES (1)".to_owned());
        assert!(
            sent.try_recv().is_err(),
            "an override is asked for before it runs"
        );
        assert!(
            !app.override_on,
            "the toggle is spent by the run it was asked for"
        );
        assert_eq!(
            app.confirm
                .as_ref()
                .expect("the override question is open")
                .kind(),
            ConfirmKind::Override,
            "the question names what it asks"
        );

        let ctx = egui::Context::default();
        frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
        let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
        frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

        let (sql, allow_write) = sent_execute(&sent);
        assert_eq!(
            sql, "INSERT INTO t VALUES (1)",
            "Confirm sends the script the dialog showed"
        );
        assert!(allow_write, "the override run is the one allowed to write");

        finish_query(&mut app, &events);
        app.run("INSERT INTO u VALUES (1)".to_owned());
        let (_, allow_write) = sent_execute(&sent);
        assert!(!allow_write, "the override does not outlive its run");
    }

    // Cancel in the dialog is the answer that must cost nothing: a script that went out anyway
    // wrote to the database the user just said no to, and the log would list a query nobody ran.
    #[test]
    fn cancelling_the_dialog_sends_and_records_nothing() {
        let (mut app, sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Production, false, "reporting");
        let key = test_key("reporting");
        events.send(Event::ContextChanged(key.clone())).unwrap();
        app.drain_events();
        assert!(app.confirm_writes, "prod asks before it writes");

        app.run("DELETE FROM t".to_owned());
        assert_eq!(
            app.confirm
                .as_ref()
                .expect("the write question is open")
                .kind(),
            ConfirmKind::Write
        );

        app.run("DROP TABLE invoices".to_owned());
        assert_eq!(
            app.confirm
                .as_ref()
                .expect("the open question stays open")
                .sql(),
            "DELETE FROM t",
            "a run asked for while the question is open replaces no script"
        );

        let ctx = egui::Context::default();
        frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
        frame_of(|ui| app.show_confirm(ui), &ctx, vec![esc()]);

        assert!(app.confirm.is_none(), "the answered dialog is gone");
        assert!(
            sent.try_recv().is_err(),
            "a cancelled question sends no command"
        );
        assert!(
            store(&app)
                .history(&key, "", 10)
                .expect("history")
                .is_empty(),
            "and records no query"
        );
    }

    // the decided allow_write comes from the kind of the question: a write question confirms a write
    // the connection itself allows, so sending an override with it skips a gate for nobody.
    #[test]
    fn confirming_a_write_question_sends_no_override() {
        let (mut app, sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Production, false, "reporting");
        events
            .send(Event::ContextChanged(test_key("reporting")))
            .unwrap();
        app.drain_events();

        app.run("UPDATE t SET a = 1".to_owned());
        let ctx = egui::Context::default();
        frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
        let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
        frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

        let (sql, allow_write) = sent_execute(&sent);
        assert_eq!(sql, "UPDATE t SET a = 1");
        assert!(!allow_write, "a confirmed write is not an override");
    }

    // the override is a read-only connection's only way to write: shown on a writable connection it
    // offers a confirmation for a run no gate blocks, and missing on a read-only one it leaves a
    // legitimate write unrunnable.
    #[test]
    fn the_editor_bar_offers_the_override_only_on_a_read_only_connection() {
        let (mut app, _sent, _events) = app_on_test_channels();
        assert!(
            texts(|ui| app.show_editor_bar(ui)).is_empty(),
            "no connection: no bar"
        );

        connect_as(&mut app, Environment::Acceptance, false, "reporting");
        let drawn = texts(|ui| app.show_editor_bar(ui));
        assert!(!names(&drawn, OVERRIDE), "{drawn:?}");

        app.connected = Some(profile(
            Some(1),
            "",
            "acerta",
            Environment::Acceptance,
            true,
        ));
        let drawn = texts(|ui| app.show_editor_bar(ui));
        assert!(names(&drawn, OVERRIDE), "{drawn:?}");

        let ctx = egui::Context::default();
        let toggle = text_center(&ctx, |ui| app.show_editor_bar(ui), OVERRIDE);
        frame_of(
            |ui| app.show_editor_bar(ui),
            &ctx,
            press_and_release(toggle),
        );
        assert!(app.override_on, "the toggle holds the override");
    }

    // acc and prod start confirming writes, but only where nobody has chosen: storing over a stored
    // "off" undoes that choice, and storing for an environment that is not sensitive asks where
    // nothing is sensitive.
    #[test]
    fn a_sensitive_database_starts_confirming_writes_only_when_unset() {
        for environment in [Environment::Acceptance, Environment::Production] {
            let (mut app, _sent, events) = app_on_test_channels();
            app.connected = Some(profile(Some(1), "", "acerta", environment, false));
            let sensitive = test_key("reporting");
            let chosen = test_key("sandbox");
            store(&app)
                .set_confirm_writes(&chosen, false)
                .expect("a choice was made before");

            events.send(Event::ContextChanged(sensitive)).unwrap();
            app.drain_events();
            assert_eq!(
                store(&app)
                    .confirm_writes(&test_key("reporting"))
                    .expect("setting"),
                Some(true),
                "{environment:?} starts confirming writes"
            );
            assert!(app.confirm_writes, "and the app shows what it stored");

            events.send(Event::ContextChanged(chosen)).unwrap();
            app.drain_events();
            assert_eq!(
                store(&app)
                    .confirm_writes(&test_key("sandbox"))
                    .expect("setting"),
                Some(false),
                "{environment:?} leaves a stored choice alone"
            );
            assert!(!app.confirm_writes, "the app follows the store");
        }

        let (mut app, _sent, events) = app_on_test_channels();
        app.connected = Some(profile(Some(1), "", "acerta", Environment::Local, false));
        let local = test_key("playground");
        events.send(Event::ContextChanged(local.clone())).unwrap();
        app.drain_events();
        assert_eq!(
            store(&app).confirm_writes(&local).expect("setting"),
            None,
            "a local database gets no setting at all"
        );
        assert!(!app.confirm_writes, "unset means off");
    }

    // a setting the store will not answer is unknown, and an unknown database of a sensitive
    // environment is asked about rather than trusted: falling back to off drops the safety gate at
    // the moment the store breaks.
    #[test]
    fn an_unreadable_setting_still_confirms_a_sensitive_database() {
        let (mut app, _sent, events) = app_on_test_channels();
        store(&app)
            .conn()
            .execute("DROP TABLE db_settings", [])
            .expect("db_settings gone");
        app.connected = Some(profile(
            Some(1),
            "",
            "acerta",
            Environment::Production,
            false,
        ));
        events
            .send(Event::ContextChanged(test_key("reporting")))
            .unwrap();
        app.drain_events();

        assert!(
            app.confirm_writes,
            "prod is asked about when its setting cannot be read"
        );
        let drawn = texts(|ui| app.show_status(ui));
        assert!(
            drawn
                .iter()
                .any(|text| text.starts_with("confirm writes is not shown: ")),
            "{drawn:?}"
        );
    }

    // the acc/prod default is a promise the app cannot keep without the store: with nothing stored the
    // database is not confirmed, and only the red line tells the user the gate they expected is not
    // there.
    #[test]
    fn a_default_the_store_refuses_leaves_the_database_unconfirmed_and_says_so() {
        let (mut app, _sent, events) = app_on_test_channels();
        store_that_takes_no_settings(store(&app));
        app.connected = Some(profile(
            Some(1),
            "",
            "acerta",
            Environment::Production,
            false,
        ));
        events
            .send(Event::ContextChanged(test_key("reporting")))
            .unwrap();
        app.drain_events();

        assert!(
            !app.confirm_writes,
            "a default that was not stored confirms nothing"
        );
        let drawn = texts(|ui| app.show_status(ui));
        assert!(
            drawn
                .iter()
                .any(|text| text.starts_with("confirm writes is not saved: ")),
            "{drawn:?}"
        );
    }

    // a toggle the store refuses must not flip the bar: a label reading "on" the store never saved
    // promises a confirmation that will never come.
    #[test]
    fn a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is() {
        let (mut app, _sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Local, false, "reporting");
        events
            .send(Event::ContextChanged(test_key("reporting")))
            .unwrap();
        app.drain_events();
        store(&app)
            .conn()
            .execute("DROP TABLE db_settings", [])
            .expect("db_settings gone");

        let ctx = egui::Context::default();
        let label = text_center(&ctx, |ui| app.show_connection(ui), "Confirm writes: off");
        frame_of(|ui| app.show_connection(ui), &ctx, press_and_release(label));

        assert!(
            names(&texts(|ui| app.show_connection(ui)), "Confirm writes: off"),
            "the bar stays where the store is"
        );
        let drawn = texts(|ui| app.show_status(ui));
        assert!(
            drawn
                .iter()
                .any(|text| text.starts_with("confirm writes is not saved: ")),
            "{drawn:?}"
        );
    }

    // the question names the database its script runs in, and the override was ticked for one
    // connection: left behind, they would run a script the user agreed to somewhere else, or carry an
    // earlier yes into the next profile.
    #[test]
    fn a_database_switch_or_a_new_connection_retires_the_question_and_the_override() {
        let (mut app, sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Acceptance, true, "reporting");
        store(&app)
            .set_confirm_writes(&test_key("sandbox"), true)
            .expect("a setting was chosen before");
        app.override_on = true;
        app.run("INSERT INTO t VALUES (1)".to_owned());
        assert!(app.confirm.is_some(), "the override question is open");

        events
            .send(Event::ContextChanged(test_key("sandbox")))
            .unwrap();
        app.drain_events();
        assert!(
            app.confirm.is_none(),
            "a switch drops the question about another database"
        );
        assert!(no_run_sent(&sent), "and nothing runs with it");
        assert!(
            app.confirm_writes,
            "the switch takes the setting of the database it landed in"
        );

        app.override_on = true;
        app.run("INSERT INTO u VALUES (1)".to_owned());
        assert!(app.confirm.is_some(), "the next question is open");
        // ticked again and not yet spent by a run: this is what the bar leaves behind.
        app.override_on = true;
        events.send(Event::Disconnected).unwrap();
        app.drain_events();
        assert!(
            app.confirm.is_none(),
            "a connection that drops mid-question leaves no question behind"
        );
        assert!(no_run_sent(&sent), "and no run with it");
        assert!(
            !app.override_on,
            "and it retires the override ticked for it"
        );
        assert!(
            !app.confirm_writes,
            "and the setting of the database it ran in"
        );

        connect_as(&mut app, Environment::Acceptance, true, "reporting");
        app.override_on = true;
        app.run("INSERT INTO v VALUES (1)".to_owned());
        assert!(
            app.confirm.is_some(),
            "a question asked on the connection before it is open"
        );
        app.override_on = true;
        events
            .send(Event::Connected {
                server: "Microsoft SQL Server 2025".to_owned(),
            })
            .unwrap();
        app.drain_events();
        assert!(
            app.confirm.is_none(),
            "a connection that replaces the one it was asked on drops that question too"
        );
        assert!(no_run_sent(&sent), "and runs nothing for it");
        assert!(
            !app.override_on,
            "and the override of the connection before it"
        );
    }

    // the bar is where the setting of the database queries run in is visible and reachable: a label
    // that flips without the store, or a store write the label never shows, leaves the user guessing
    // which of their runs will be asked about; without a named database there is nothing to toggle.
    #[test]
    fn the_bar_shows_and_toggles_confirm_writes_for_the_current_database() {
        let (mut app, _sent, events) = app_on_test_channels();
        app.connected = Some(profile(Some(1), "", "acerta", Environment::Local, false));
        app.session.server = Some("Microsoft SQL Server 2022".to_owned());
        let drawn = texts(|ui| app.show_connection(ui));
        assert!(
            !drawn.iter().any(|text| text.starts_with("Confirm writes")),
            "no database named: no toggle: {drawn:?}"
        );

        let key = test_key("reporting");
        events.send(Event::ContextChanged(key.clone())).unwrap();
        app.drain_events();

        let drawn = texts(|ui| app.show_connection(ui));
        assert!(names(&drawn, "Confirm writes: off"), "{drawn:?}");

        let ctx = egui::Context::default();
        let label = text_center(&ctx, |ui| app.show_connection(ui), "Confirm writes: off");
        frame_of(|ui| app.show_connection(ui), &ctx, press_and_release(label));
        assert_eq!(
            store(&app).confirm_writes(&key).expect("setting"),
            Some(true),
            "the click reaches the store"
        );
        assert!(
            names(&texts(|ui| app.show_connection(ui)), "Confirm writes: on"),
            "and the bar shows it"
        );

        let label = text_center(&ctx, |ui| app.show_connection(ui), "Confirm writes: on");
        frame_of(|ui| app.show_connection(ui), &ctx, press_and_release(label));
        assert_eq!(
            store(&app).confirm_writes(&key).expect("setting"),
            Some(false),
            "the second click puts it back"
        );
    }

    // a running query has to be stoppable from the UI: the flag is the only channel to a thread that
    // reads no commands while it is inside a query, and a bar without the button or Esc leaves the
    // user waiting for a query they gave up on. Idle, that way out is not there to click and Esc is
    // left to the rest of the window.
    #[test]
    fn the_cancel_button_and_esc_ask_the_worker_to_stop() {
        let (mut app, _sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Local, false, "reporting");
        assert!(
            !names(&texts(|ui| app.show_editor_bar(ui)), CANCEL),
            "no query running: no way out offered"
        );

        app.run("SELECT 1".to_owned());

        let drawn = texts(|ui| app.show_editor_bar(ui));
        assert!(names(&drawn, CANCEL), "a running query offers a way out");

        let ctx = egui::Context::default();
        let button = text_center(&ctx, |ui| app.show_editor_bar(ui), CANCEL);
        frame_of(
            |ui| app.show_editor_bar(ui),
            &ctx,
            press_and_release(button),
        );
        assert!(
            app.worker.cancel.load(Ordering::Relaxed),
            "the button sets the flag"
        );

        finish_query(&mut app, &events);
        // the DB thread clears the flag when it takes the next command; the test does it here.
        app.worker.cancel.store(false, Ordering::Relaxed);
        assert!(
            !names(&texts(|ui| app.show_editor_bar(ui)), CANCEL),
            "an answered query needs no way out"
        );
        frame_of(|ui| app.show_editor_bar(ui), &ctx, vec![esc()]);
        assert!(
            !app.worker.cancel.load(Ordering::Relaxed),
            "and Esc is left to the rest of the window"
        );

        app.run("SELECT 2".to_owned());
        frame_of(|ui| app.show_editor_bar(ui), &ctx, vec![esc()]);
        assert!(
            app.worker.cancel.load(Ordering::Relaxed),
            "while a query runs, Esc asks too"
        );
    }

    // "cancelling…" is a promise the DB thread has to answer: stuck on it the user never reads the
    // "cancelled" the worker reported, nor the rows of the query that came after it.
    #[test]
    fn the_status_says_cancelling_until_the_worker_answers() {
        let (mut app, _sent, events) = app_on_test_channels();
        connect_as(&mut app, Environment::Local, false, "reporting");
        app.run("SELECT 1".to_owned());
        app.request_cancel();

        let drawn = texts(|ui| app.show_status(ui));
        assert!(names(&drawn, CANCELLING), "{drawn:?}");
        assert!(
            !drawn.iter().any(|text| text.ends_with("rows…")),
            "it replaces the row count: {drawn:?}"
        );

        events
            .send(Event::QueryFailed {
                query_id: app.session.query_id,
                message: "cancelled".to_owned(),
            })
            .unwrap();
        app.drain_events();
        let drawn = texts(|ui| app.show_status(ui));
        assert!(!names(&drawn, CANCELLING), "the answer replaces it");
        assert!(names(&drawn, "cancelled"), "{drawn:?}");

        app.run("SELECT 2".to_owned());
        assert!(
            !names(&texts(|ui| app.show_status(ui)), CANCELLING),
            "a new query does not inherit the cancel"
        );
    }
}
