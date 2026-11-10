//! The application window: the panes, the session state, and the DB thread behind them.

use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::CreationContext;

use crate::conn::config::DbKey;
use crate::db::catalog::{CatalogObject, Item, Node};
use crate::db::protocol::{Command, Event};
use crate::db::worker::{self, WorkerHandle};
use crate::model::plan::{Plan, parse_showplan};
use crate::store::db::{Store, StoreError};
use crate::store::favorites::TableRef;
use crate::store::profiles::Profile;
use crate::store::secrets::{self, SecretError};
use crate::ui::editor::{Editor, EditorAction};
use crate::ui::explorer::{Explorer, select_top_sql};
use crate::ui::grid::Selection;
use crate::ui::history::HistoryPanel;
use crate::ui::palette::{Palette, PaletteAction};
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

/// Which part of the results area is on screen: one of the query's result sets, or its plans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResultsTab {
    /// The result set at this index.
    Set(usize),
    /// The plans of the query.
    Plan,
}

/// What the open run-gate question was asked for: a run, or the plan of a run that really happens.
#[derive(Clone, Copy)]
enum Asked {
    Run,
    ActualPlan,
}

/// The question the run gate wants asked, and what confirming it sends.
struct Question {
    dialog: ConfirmDialog,
    asked: Asked,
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
    /// The request the gate wants asked about, while its dialog is open.
    confirm: Option<Question>,
    /// Confirm-before-write per database of the connected server: the bar shows the entry of the
    /// database queries run in, the tree one check mark per database; unset means off.
    confirm_writes: BTreeMap<String, bool>,
    /// The objects of a database, as the server listed them, filled only by `Catalog` events.
    catalog: HashMap<DbKey, Vec<CatalogObject>>,
    /// The database whose objects are on their way: switching to it again before the answer comes
    /// back should not ask for them a second time.
    catalog_pending: Option<DbKey>,
    /// The quick object search of Ctrl+P.
    palette: Palette,
    /// Char index in the buffer where a name from the search goes: the editor's cursor, as egui
    /// holds it for the buffer.
    insert_at: usize,
    /// Id of the definition the app last asked for; an answer under another id is stale.
    definition_id: u64,
    /// Why the last definition was not shown: an object the catalog does not know, or the server
    /// refusing to read it.
    definition_error: Option<String>,
    /// A cancel the DB thread has not answered yet.
    cancelling: bool,
    /// Which part of the results area is on screen.
    tab: ResultsTab,
    widths: Vec<Vec<f32>>,
    /// The execution plans of the query on screen, one per statement.
    plans: Vec<Plan>,
    /// Why a plan of the query on screen could not be read.
    plan_error: Option<String>,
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
            confirm_writes: BTreeMap::new(),
            catalog: HashMap::new(),
            catalog_pending: None,
            palette: Palette::new(),
            insert_at: 0,
            definition_id: 0,
            definition_error: None,
            cancelling: false,
            tab: ResultsTab::Set(0),
            widths: Vec::new(),
            plans: Vec::new(),
            plan_error: None,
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
                if let Event::Explored {
                    node: Node::Databases,
                    items,
                    ..
                } = &event
                {
                    self.show_confirm_writes_of(items);
                }
                continue;
            }
            match event {
                // The app routes these three; the session has nothing to do with them.
                // A catalog answer names the database it was read from, which need not be the one
                // queries run in now: a switch that came between the ask and the answer would
                // otherwise file these objects under the database the user switched to.
                Event::Catalog { database, objects } => {
                    self.catalog_pending = None;
                    if let Some(context) = self.session.context.as_ref() {
                        let key = DbKey {
                            server_name: context.server_name.clone(),
                            database,
                        };
                        self.catalog.insert(key, objects);
                    }
                }
                Event::Definition { request_id, text } => {
                    if request_id == self.definition_id {
                        self.editor.set_text(text);
                        self.definition_error = None;
                    }
                }
                Event::DefinitionFailed {
                    request_id,
                    message,
                } => {
                    if request_id == self.definition_id {
                        self.definition_error = Some(message);
                    }
                }
                // The plans belong to the query that asked for them: one of a query the user
                // replaced would take the results of the query now on screen.
                Event::Plan { query_id, xml } => {
                    if query_id == self.session.query_id {
                        self.show_plans(&xml);
                    }
                }
                event => {
                    match &event {
                        Event::ConnectFailed { message } => {
                            self.connected = None;
                            self.profiles.set_error(Some(message.clone()));
                        }
                        Event::Connected { .. } => {
                            self.profiles.set_error(None);
                            self.use_error = None;
                            self.settings_error = None;
                            self.definition_error = None;
                            self.retire_run_state();
                            self.explorer.reset();
                            self.request_databases();
                        }
                        Event::Disconnected => {
                            self.connected = None;
                            self.profiles.set_error(None);
                            self.use_error = None;
                            self.definition_error = None;
                            self.retire_run_state();
                            self.explorer.reset();
                        }
                        Event::ContextChanged(key) => {
                            self.use_error = None;
                            // The question names the database its script runs in, so it goes with
                            // the database it was asked for; answering it after a switch would run
                            // the script somewhere the user never agreed to.
                            self.confirm = None;
                            self.load_confirm_writes(key);
                            self.set_history(self.read_history(key));
                            self.reload_favorites(&key.server_name);
                            self.request_catalog(key);
                        }
                        Event::UseFailed { database, message } => {
                            // A catalog the DB thread could not read is reported as a database this
                            // connection cannot read, so the ask goes back on the table.
                            if self
                                .catalog_pending
                                .as_ref()
                                .is_some_and(|pending| pending.database == *database)
                            {
                                self.catalog_pending = None;
                            }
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
    }

    /// Files the plans a query reported where the results area draws them: every showplan document
    /// through the parser, one entry per statement. The first document the parser refuses says so in
    /// the status line, and the plans that did parse stay on screen.
    fn show_plans(&mut self, xml: &[String]) {
        let mut parsed = Vec::new();
        let mut refused: Option<String> = None;
        for document in xml {
            match parse_showplan(document) {
                Ok(plans) => parsed.extend(plans),
                Err(message) => {
                    if refused.is_none() {
                        refused = Some(format!("the plan is not readable: {message}"));
                    }
                }
            }
        }
        self.plan_error = refused;
        self.plans = parsed;
        if !self.plans.is_empty() {
            self.tab = ResultsTab::Plan;
        }
    }

    /// Asks the DB thread for the objects of `key` unless they are cached for it or on their way;
    /// completion, quick search and go-to-definition have nothing to offer without them.
    fn request_catalog(&mut self, key: &DbKey) {
        if self.catalog.contains_key(key) || self.catalog_pending.as_ref() == Some(key) {
            return;
        }
        self.catalog_pending = Some(key.clone());
        self.send(Command::LoadCatalog {
            database: key.database.clone(),
        });
    }

    /// The objects of the database queries run in: what completion, quick search and
    /// go-to-definition work from, empty while the server has not answered for it.
    pub(super) fn catalog_objects(&self) -> &[CatalogObject] {
        objects_of(&self.catalog, self.session.context.as_ref())
    }

    /// The editor bar and the buffer of this frame, over the objects of the database queries run
    /// in: what the buffer asks for comes back to the frame that drew it. The cursor egui keeps
    /// for the buffer is remembered with it, because that is where a name from the search goes.
    pub(super) fn show_editor(&mut self, ui: &mut egui::Ui) -> Option<EditorAction> {
        self.show_editor_bar(ui);
        let objects = objects_of(&self.catalog, self.session.context.as_ref());
        let asked = self.editor.show(ui, objects);
        self.insert_at = editor_cursor(ui, &self.editor.text);
        asked
    }

    /// The search of the current frame: Ctrl+P opens it over the objects of the database queries
    /// run in, and what it chose is carried out.
    pub(super) fn show_search(&mut self, ui: &egui::Ui) {
        let ctx = ui.ctx();
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::P)) {
            self.palette.open();
        }
        let objects = objects_of(&self.catalog, self.session.context.as_ref());
        let chosen = self.palette.show(ctx, objects);
        if let Some(action) = chosen {
            self.apply_palette_action(action);
        }
    }

    /// Carries out what the quick search asked for against the buffer, the run and the DB thread.
    pub(super) fn apply_palette_action(&mut self, action: PaletteAction) {
        match action {
            PaletteAction::SelectTop { schema, name } => {
                let Some(database) = self.current_database() else {
                    return;
                };
                let table = TableRef { schema, name };
                let sql = select_top_sql(&database, &table);
                self.editor.set_text(sql.clone());
                self.run(sql);
            }
            PaletteAction::Definition { schema, name } => {
                if let Some(database) = self.current_database() {
                    self.request_definition(&database, &schema, &name);
                }
            }
            PaletteAction::InsertName(name) => self.insert_at_cursor(&name),
        }
    }

    /// The database queries run in, which is the one the search's objects came from.
    fn current_database(&self) -> Option<String> {
        self.session
            .context
            .as_ref()
            .map(|context| context.database.clone())
    }

    /// Puts `name` in the buffer where its cursor stood, leaving the rest of the buffer where it
    /// is; the cursor index counts characters, the buffer is cut at a byte.
    fn insert_at_cursor(&mut self, name: &str) {
        let at = self.insert_at.min(self.editor.text.chars().count());
        let byte = self
            .editor
            .text
            .char_indices()
            .nth(at)
            .map_or(self.editor.text.len(), |(byte, _)| byte);
        self.editor.text.insert_str(byte, name);
        self.insert_at = at + name.chars().count();
    }

    /// Asks the DB thread for the source of the object the editor names. The catalog decides
    /// which object that is: an identifier without a schema is the one it holds under that name,
    /// `dbo` first. A name the catalog does not know is said so instead of asking the server for
    /// an object that cannot be there.
    pub(super) fn go_to_definition(&mut self, schema: Option<&str>, name: &str) {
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
                self.request_definition(&database, &schema, &object);
            }
            _ => self.definition_error = Some(format!("not found: {name}")),
        }
    }

    /// Asks the DB thread for the source of one object, under an id that retires the answer of
    /// every earlier question.
    pub(super) fn request_definition(&mut self, database: &str, schema: &str, object: &str) {
        self.definition_id += 1;
        self.definition_error = None;
        self.send(Command::Definition {
            request_id: self.definition_id,
            database: database.to_owned(),
            schema: schema.to_owned(),
            object: object.to_owned(),
        });
    }

    /// Turns confirm-before-write for `database` over in the store and shows the tree what it
    /// took; a store that refuses leaves the app on what it still holds.
    pub(super) fn set_confirm_writes(&mut self, database: &str, on: bool) {
        let Some(server_name) = self
            .session
            .context
            .as_ref()
            .map(|context| context.server_name.clone())
        else {
            return;
        };
        let key = DbKey {
            server_name,
            database: database.to_owned(),
        };
        let written = self
            .store
            .as_ref()
            .map(|store| store.set_confirm_writes(&key, on));
        match written {
            Some(Ok(())) => {
                self.confirm_writes.insert(key.database, on);
                self.settings_error = None;
            }
            Some(Err(error)) => {
                self.settings_error = Some(format!("confirm writes is not saved: {error}"));
            }
            None => {}
        }
    }

    /// Whether writes to the database queries run in are confirmed first: what the app holds for
    /// it, which is what the bar above the connection shows.
    pub(super) fn confirm_writes_on(&self) -> bool {
        self.session.context.as_ref().is_some_and(|context| {
            self.confirm_writes
                .get(&context.database)
                .is_some_and(|on| *on)
        })
    }

    /// The stored setting of every database the tree just listed, so its menu shows the check
    /// where the store has one.
    pub(super) fn show_confirm_writes_of(&mut self, databases: &[Item]) {
        let read = match (self.session.context.as_ref(), self.store.as_ref()) {
            (Some(context), Some(store)) => databases
                .iter()
                .map(|database| {
                    let key = DbKey {
                        server_name: context.server_name.clone(),
                        database: database.name.clone(),
                    };
                    (database.name.clone(), store.confirm_writes(&key))
                })
                .collect::<Vec<_>>(),
            _ => return,
        };
        for (database, setting) in read {
            match setting {
                Ok(on) => {
                    self.confirm_writes.insert(database, on.unwrap_or(false));
                }
                Err(error) => {
                    self.settings_error = Some(format!("confirm writes is not shown: {error}"));
                }
            }
        }
    }
}

/// The objects cached for `context`, empty while the server has not answered for it.
fn objects_of<'a>(
    catalog: &'a HashMap<DbKey, Vec<CatalogObject>>,
    context: Option<&'a DbKey>,
) -> &'a [CatalogObject] {
    context
        .and_then(|key| catalog.get(key))
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// Whether `object` is the one the editor names: it carries `name`, and when the identifier names
/// a schema, that schema too.
fn named(object: &CatalogObject, name: &str, schema: Option<&str>) -> bool {
    object.name.eq_ignore_ascii_case(name)
        && schema.is_none_or(|schema| object.schema.eq_ignore_ascii_case(schema))
}

/// Stable id of the editor's `TextEdit` — `TEXT_ID` of [`crate::ui::editor`] — in the scope its
/// panel draws it, so egui's cursor for the buffer can be read back.
const EDITOR_ID: &str = "sql-editor";

/// Char index of the editor's cursor: the end of `buffer` while egui holds no cursor for it, which
/// is the case right after the buffer was replaced.
fn editor_cursor(ui: &egui::Ui, buffer: &str) -> usize {
    egui::text_edit::TextEditState::load(ui.ctx(), ui.make_persistent_id(EDITOR_ID))
        .and_then(|state| state.cursor.char_range())
        .map_or(buffer.chars().count(), |range| range.secondary.index.0)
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
        let asked = egui::Panel::top("editor")
            .resizable(true)
            .show(ui, |ui| self.show_editor(ui))
            .inner;
        egui::CentralPanel::default().show(ui, |ui| self.show_results(ui));

        self.show_search(ui);

        match asked {
            Some(EditorAction::Run(sql)) => self.run(sql),
            Some(EditorAction::Explain { sql, actual }) => self.explain(sql, actual),
            Some(EditorAction::GoToDefinition { schema, name }) => {
                self.go_to_definition(schema.as_deref(), &name);
            }
            None => {}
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
