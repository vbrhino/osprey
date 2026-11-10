//! The application window: the panes, the session state, and the DB thread behind them.

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::CreationContext;

use crate::db::protocol::{Command, Event};
use crate::db::worker::{self, WorkerHandle};
use crate::store::db::{Store, StoreError};
use crate::store::favorites::TableRef;
use crate::store::profiles::Profile;
use crate::store::secrets::{self, SecretError};
use crate::ui::editor::{Editor, EditorAction};
use crate::ui::explorer::Explorer;
use crate::ui::grid::Selection;
use crate::ui::history::HistoryPanel;
use crate::ui::profiles::ProfileManager;
use crate::ui::run_gate::ConfirmDialog;
use crate::ui::session::Session;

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
    /// The script the result sets on screen came from; an `INSERT` export names its table after it.
    query_sql: Option<String>,
    /// The cell the viewer shows, per result set of the query on screen.
    cell: Vec<Option<Selection>>,
    /// The export the app last asked for, and the channel its thread reports back on.
    export: Option<export::Export>,
    export_tx: Sender<export::Export>,
    export_rx: Receiver<export::Export>,
    /// Where the app asks for the file an export writes to.
    dialog: export::Dialog,
    /// Why a copy did not put the set on the clipboard.
    copy_error: Option<String>,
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
        let (export_tx, export_rx) = std::sync::mpsc::channel();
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
            query_sql: None,
            cell: Vec::new(),
            export: None,
            export_tx,
            export_rx,
            dialog: export::Dialog::default(),
            copy_error: None,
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.drain_exports();

        egui::Panel::top("connection").show(ui, |ui| self.show_connection(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.show_status(ui));
        self.show_cell_viewer(ui);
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

mod connection;
mod export;
mod panels;
mod run;
mod view;

#[cfg(test)]
mod tests;
