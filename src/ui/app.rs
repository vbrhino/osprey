//! The application window: the panes, the session state, and the DB thread behind them.

use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::CreationContext;

use crate::ai::runner::{self, AiCommand, AiHandle};
use crate::conn::config::DbKey;
use crate::db::catalog::{CatalogObject, Item, Node};
use crate::db::protocol::{Command, Event};
use crate::db::worker::{self, WorkerHandle};
use crate::model::plan::parse_showplan;
use crate::model::result::{CapacityError, ColumnMeta, ResultSet};
use crate::store::ai::AiProvider;
use crate::store::db::{Store, StoreError};
use crate::store::favorites::TableRef;
use crate::store::profiles::Profile;
use crate::store::secrets::{self, SecretError};
use crate::store::tabs::SavedTab;
use crate::ui::ai_panel::AiPanel;
use crate::ui::editor::EditorAction;
use crate::ui::explorer::{Explorer, select_top_sql};
use crate::ui::grid::Selection;
use crate::ui::history::HistoryPanel;
use crate::ui::palette::{Palette, PaletteAction};
use crate::ui::profiles::ProfileManager;
use crate::ui::run_gate::ConfirmDialog;
use crate::ui::session::{Session, Status};
use crate::ui::settings::Settings;
use crate::ui::tabs::{Tab, Tabs};
use crate::ui::theme;

/// How long the app waits between two looks at the open tabs.
const TABS_SAVED_AFTER: Duration = Duration::from_secs(30);

/// The connection an app runs its tabs on when the open connection was made from a profile the
/// store has no row for yet.
pub(super) const NO_PROFILE: i64 = 0;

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

/// Which part of a tab's results is on screen: one of its result sets, one of the sets it pinned,
/// or its plans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResultsTab {
    /// The result set at this index of the tab.
    Set(usize),
    /// The set pinned at this index of the tab.
    Pinned(usize),
    /// The plans of the query the tab ran.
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

/// Which half of the side panel is on screen.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Side {
    /// The query log of the database queries run in.
    #[default]
    History,
    /// The AI panel.
    Ai,
}

/// The window: connection bar, SQL editor tabs, result sets and status line, fed by the DB thread.
pub struct App {
    worker: WorkerHandle,
    /// The AI thread: the commands it takes and the answers streaming back.
    ai: AiHandle,
    session: Session,
    /// The editor tabs: each holds its own buffer, result sets, plans and pinned sets.
    tabs: Tabs,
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
    /// Why the open tabs could not be read from, or written back to, the store.
    tabs_error: Option<String>,
    /// Why the last run or plan request was refused.
    run_error: Option<String>,
    keychain: Keychain,
    /// The saved connections, listed while no connection is open.
    profiles: ProfileManager,
    /// The profile the open connection was made from, kept without its password.
    connected: Option<Profile>,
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
    /// The AI panel of the side panel.
    ai_panel: AiPanel,
    /// The configured AI providers, as the store holds them.
    ai_providers: Vec<AiProvider>,
    /// Why an AI request was refused, or a provider could not be read or written.
    ai_error: Option<String>,
    /// Id of the AI request the panel follows; a new request retires the answer of the old one.
    ai_request_id: u64,
    /// The AI provider settings window.
    settings: Settings,
    /// Whether the settings window is open.
    settings_open: bool,
    /// Which half of the side panel is on screen.
    side: Side,
    /// The quick object search of Ctrl+P.
    palette: Palette,
    /// Char index in the buffer where a name from the search or an inserted AI block goes: the
    /// editor's cursor, as egui holds it for the buffer.
    insert_at: usize,
    /// The part of the buffer of the tab on screen its cursor selects: a range of characters, as
    /// egui held its cursor for the last frame the editor was drawn.
    editor_selection: Option<(usize, usize)>,
    /// Id of the definition the app last asked for; an answer under another id is stale.
    definition_id: u64,
    /// What the tab the last definition asked for is titled after.
    definition_title: Option<String>,
    /// Why the last definition was not shown: an object the catalog does not know, or the server
    /// refusing to read it.
    definition_error: Option<String>,
    /// A cancel the DB thread has not answered yet.
    cancelling: bool,
    /// Which part of the tab on screen its results area shows.
    tab: ResultsTab,
    /// Id of the tab `tab`, `widths`, `cell` and `query_sql` belong to: another tab on screen
    /// retires them with it.
    results_of: u64,
    widths: Vec<Vec<f32>>,
    /// Bytes of cell text a set may hold before its query fails: `ARENA_LIMIT`, the largest arena
    /// the grid can read. A test sets a smaller one to reach that failure without filling 4 GiB.
    append_limit: usize,
    /// Why a plan of the tab on screen could not be read.
    plan_error: Option<String>,
    /// The script the result sets of the tab on screen came from; an `INSERT` export names its
    /// table after it.
    query_sql: Option<String>,
    /// The cell the viewer shows, per slot of the tab on screen.
    cell: Vec<Option<Selection>>,
    /// The chip of a table tab's filter bar whose value box takes the keyboard: set by a header's
    /// `Filter on column`, spent by the next frame that draws the bar.
    filter_focus: Option<usize>,
    /// The buffer of the tab on screen as of the last frame: what changes it is the user typing,
    /// which is the one thing that turns a table tab into a free query tab.
    editor_text: String,
    /// When the open tabs were last compared with the store, and what the store holds.
    tabs_saved: Instant,
    saved_tabs: Vec<SavedTab>,
    /// The export the app last asked for, and the channel its thread reports back on.
    export: Option<export::Export>,
    export_tx: Sender<export::Export>,
    export_rx: Receiver<export::Export>,
    /// The local sort the app waits on: what it asked for, and the channel its thread reports back
    /// on.
    sort: Option<sort::Asking>,
    sort_tx: Sender<sort::Answer>,
    sort_rx: Receiver<sort::Answer>,
    /// Which set the row order of a tab belongs to: the tab that was sorted and the result tab it
    /// was sorted in. A tab keeps one order, so its other sets are drawn as they came.
    sorted_slot: Option<(u64, ResultsTab)>,
    /// Where the app asks for the file an export writes to.
    dialog: export::Dialog,
    /// Why a copy did not put the set on the clipboard.
    copy_error: Option<String>,
}

impl App {
    /// Starts the DB thread, which asks the window for a repaint whenever it sends an event, and
    /// opens the store the profiles and history live in.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let ctx = cc.egui_ctx.clone();
        let ai_ctx = cc.egui_ctx.clone();
        let (store, store_error) = open_store(Store::open_default);
        Self::with_worker(
            worker::spawn(move || ctx.request_repaint()),
            runner::spawn(move || ai_ctx.request_repaint()),
            store,
            store_error,
        )
    }

    /// The app around an already running `worker` and `ai`, on `store` and the reason it is not
    /// the file. Its tabs and providers are the ones the store saved.
    fn with_worker(
        worker: WorkerHandle,
        ai: AiHandle,
        store: Option<Store>,
        store_error: Option<String>,
    ) -> Self {
        let (export_tx, export_rx) = std::sync::mpsc::channel();
        let (sort_tx, sort_rx) = std::sync::mpsc::channel();
        let (mut tabs, tabs_error) = open_tabs(store.as_ref());
        let (ai_providers, ai_error) = open_ai_providers(store.as_ref());
        let saved_tabs = tabs.saved();
        let results_of = tabs.active().id;
        let mut app = Self {
            worker,
            ai,
            session: Session::default(),
            tabs,
            store,
            store_error,
            history_error: None,
            keychain: Keychain::default(),
            profiles: ProfileManager::new(Vec::new()),
            connected: None,
            explorer: Explorer::new(),
            history: HistoryPanel::new(),
            favorites: BTreeMap::new(),
            favorites_error: None,
            use_error: None,
            settings_error: None,
            tabs_error,
            run_error: None,
            override_on: false,
            confirm: None,
            confirm_writes: BTreeMap::new(),
            catalog: HashMap::new(),
            catalog_pending: None,
            ai_panel: AiPanel::new(),
            ai_providers: ai_providers.clone(),
            ai_error,
            ai_request_id: 0,
            settings: Settings::new(ai_providers),
            settings_open: false,
            side: Side::default(),
            palette: Palette::new(),
            insert_at: 0,
            editor_selection: None,
            definition_id: 0,
            definition_title: None,
            definition_error: None,
            cancelling: false,
            tab: ResultsTab::Set(0),
            results_of,
            widths: Vec::new(),
            append_limit: ARENA_LIMIT,
            plan_error: None,
            query_sql: None,
            cell: Vec::new(),
            filter_focus: None,
            editor_text: String::new(),
            tabs_saved: Instant::now(),
            saved_tabs,
            export: None,
            export_tx,
            export_rx,
            sort: None,
            sort_tx,
            sort_rx,
            sorted_slot: None,
            dialog: export::Dialog::default(),
            copy_error: None,
        };
        app.reload_profiles();
        app
    }

    /// Hands every AI answer that arrived since the last frame to the panel, which keeps following
    /// only the request it started.
    fn drain_ai_events(&mut self) {
        while let Ok(event) = self.ai.events.try_recv() {
            self.ai_panel.apply(&event);
        }
    }

    /// Hands every event that arrived since the last frame to the tree first, then to the tab that
    /// ran its query, the session and the connection manager, waiting for none of them.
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
                        self.show_definition(text);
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
                // A result set belongs to the tab that ran the query: it opens there whichever tab
                // the user is looking at, and a tab the user closed drops it.
                Event::ResultStarted {
                    query_id,
                    set_index,
                    columns,
                } => {
                    self.begin_set(query_id, set_index, columns);
                }
                Event::Rows {
                    query_id,
                    set_index,
                    rows,
                } => {
                    // The chunk goes to the tab that ran the query; the session counts its rows by
                    // the rule of its own reducer — the latest query, still running — taken from
                    // the chunk before it moves, so a chunk whose tab the user closed is counted
                    // too and one of a query the session no longer runs is counted nowhere.
                    let counted = query_id == self.session.query_id && self.session.is_running();
                    let received = rows.row_count() as u64;
                    self.add_rows(query_id, set_index, rows);
                    if counted && let Status::Running { rows: seen } = &mut self.session.status {
                        *seen += received;
                    }
                }
                // The plans belong to the tab that asked for them: one of a query the user
                // replaced would take the results of the tab now on screen.
                Event::Plan { query_id, xml } => self.show_plans(query_id, &xml),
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
                            let profile_id = self.tab_profile_id();
                            self.connected = None;
                            self.profiles.set_error(None);
                            self.use_error = None;
                            self.definition_error = None;
                            self.retire_run_state();
                            self.tabs.disconnected(profile_id);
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
                        Event::QueryDone {
                            query_id,
                            elapsed,
                            total_rows,
                        } => {
                            self.finish_tab(
                                *query_id,
                                Status::Done {
                                    rows: *total_rows,
                                    elapsed: *elapsed,
                                },
                            );
                        }
                        Event::QueryFailed { query_id, message } => {
                            self.finish_tab(*query_id, Status::Failed(message.clone()));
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

    /// The connection the tabs follow: the id of the profile the open connection was made from,
    /// `NO_PROFILE` for a profile the store has no row for yet.
    pub(super) fn tab_profile_id(&self) -> i64 {
        self.connected
            .as_ref()
            .and_then(|profile| profile.id)
            .unwrap_or(NO_PROFILE)
    }

    /// The tab still streaming `query_id`, unless it gave up on that query itself.
    fn streaming(&mut self, query_id: u64) -> Option<&mut Tab> {
        let profile_id = self.tab_profile_id();
        self.tabs
            .running(profile_id, query_id)
            .filter(|tab| matches!(tab.status, Status::Running { .. }))
    }

    /// Opens a result set of the running query in the tab that ran it.
    fn begin_set(&mut self, query_id: u64, set_index: usize, columns: Vec<ColumnMeta>) {
        if let Some(tab) = self.streaming(query_id) {
            *set_at(tab, set_index) = ResultSet::new(columns);
        }
    }

    /// Appends a chunk to the set of the tab that ran its query and counts its rows in that tab's
    /// status: a tab the user closed takes none, and a set whose cell text no longer fits fails the
    /// query in that tab, where the grid would otherwise read cells past the end of the arena.
    fn add_rows(&mut self, query_id: u64, set_index: usize, rows: ResultSet) {
        let limit = self.append_limit;
        let Some(tab) = self.streaming(query_id) else {
            return;
        };
        let received = rows.row_count() as u64;
        let set = set_at(tab, set_index);
        if set.columns().is_empty() {
            // A chunk that arrived without a `ResultStarted` brings its own columns, where
            // `append` would shift its offsets against a column count that is not its own.
            *set = rows;
        } else if let Err(CapacityError) = append_rows(set, rows, limit) {
            let message = "result too large".to_owned();
            tab.status = Status::Failed(message.clone());
            self.session.status = Status::Failed(message);
            self.tabs.finish(self.tab_profile_id());
            return;
        }
        if let Status::Running { rows } = &mut tab.status {
            *rows += received;
        }
    }

    /// Ends the query in the tab that ran it, whichever tab is on screen, and stops its events; a
    /// tab that gave up on the query itself keeps the failure it found.
    fn finish_tab(&mut self, query_id: u64, status: Status) {
        let profile_id = self.tab_profile_id();
        if let Some(tab) = self.tabs.running(profile_id, query_id) {
            if matches!(tab.status, Status::Running { .. }) {
                tab.status = status;
            }
            self.tabs.finish(profile_id);
        }
    }

    /// Ends the query in flight in the tab that ran it, with `message`: a DB thread that closed its
    /// channel, or a connection that went down, will not answer it.
    fn end_running_tab(&mut self, message: &str) {
        self.finish_tab(self.session.query_id, Status::Failed(message.to_owned()));
    }

    /// Files the plans a query reported in the tab that asked for them: every showplan document
    /// through the parser, one entry per statement. The first document the parser refuses says so
    /// in the status line, and the plans that did parse stay on screen.
    fn show_plans(&mut self, query_id: u64, xml: &[String]) {
        let active = self.tabs.active().id;
        let profile_id = self.tab_profile_id();
        let Some(tab) = self.tabs.running(profile_id, query_id) else {
            return;
        };
        let on_screen = tab.id == active;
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
        tab.plans = parsed;
        if !on_screen {
            return;
        }
        self.plan_error = refused;
        if !tab.plans.is_empty() {
            self.tab = ResultsTab::Plan;
        }
    }

    /// Shows the source of an object in a new tab titled after it, leaving the buffer the user was
    /// typing where it was.
    fn show_definition(&mut self, text: String) {
        self.definition_error = None;
        self.tabs.add();
        let tab = self.tabs.active();
        if let Some(title) = self.definition_title.take() {
            tab.title = title;
        }
        tab.editor.set_text(text);
    }

    /// Writes the open tabs to the store when they hold something the store does not; a store that
    /// refuses says so in the status line and is asked again in a while.
    pub(super) fn save_tabs(&mut self) {
        self.tabs_saved = Instant::now();
        let saved = self.tabs.saved();
        if saved == self.saved_tabs {
            return;
        }
        match self.store.as_ref().map(|store| store.save_tabs(&saved)) {
            Some(Ok(())) => {
                self.saved_tabs = saved;
                self.tabs_error = None;
            }
            Some(Err(error)) => {
                self.tabs_error = Some(format!("tabs are not saved: {error}"));
            }
            None => {}
        }
    }

    /// Gives the open tabs a place in the store every [`TABS_SAVED_AFTER`], so a window that dies
    /// without an exit still comes back with its buffers.
    pub(super) fn save_tabs_when_due(&mut self) {
        if self.tabs_saved.elapsed() >= TABS_SAVED_AFTER {
            self.save_tabs();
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

    /// The tab strip, the editor bar and the buffer of this tab, over the objects of the database
    /// queries run in: what the buffer asks for comes back to the frame that drew it. The cursor
    /// egui keeps for the buffer is remembered with it, because that is where a name from the
    /// search goes.
    pub(super) fn show_editor(&mut self, ui: &mut egui::Ui) -> Option<EditorAction> {
        self.tabs.show_bar(ui);
        self.show_editor_bar(ui);
        let objects = objects_of(&self.catalog, self.session.context.as_ref());
        let tab = self.tabs.active();
        let asked = tab.editor.show(ui, objects);
        let (caret, range) = editor_caret(ui, &tab.editor.text);
        self.insert_at = caret;
        self.editor_selection = range;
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
                self.tabs.active().editor.set_text(sql.clone());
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

    /// Puts `name` in the buffer of the tab on screen where its cursor stood, leaving the rest of
    /// the buffer where it is; the cursor index counts characters, the buffer is cut at a byte.
    fn insert_at_cursor(&mut self, name: &str) {
        let tab = self.tabs.active();
        let at = self.insert_at.min(tab.editor.text.chars().count());
        let byte = byte_at(&tab.editor.text, at);
        tab.editor.text.insert_str(byte, name);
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
    /// every earlier question, and for a tab titled after that object.
    pub(super) fn request_definition(&mut self, database: &str, schema: &str, object: &str) {
        self.definition_id += 1;
        self.definition_title = Some(object.to_owned());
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

/// The tabs the store saved, and why it could not read them.
fn open_tabs(store: Option<&Store>) -> (Tabs, Option<String>) {
    match store.map(Store::tabs) {
        Some(Ok(saved)) => (Tabs::new(saved), None),
        Some(Err(error)) => (
            Tabs::new(Vec::new()),
            Some(format!("tabs are not shown: {error}")),
        ),
        None => (Tabs::new(Vec::new()), None),
    }
}

/// The AI providers the store holds, and why it could not read them.
fn open_ai_providers(store: Option<&Store>) -> (Vec<AiProvider>, Option<String>) {
    match store.map(Store::ai_providers) {
        Some(Ok(providers)) => (providers, None),
        Some(Err(error)) => (
            Vec::new(),
            Some(format!("AI providers are not shown: {error}")),
        ),
        None => (Vec::new(), None),
    }
}

/// The largest arena a result set can hold: its cells are indexed by `u32` byte offsets, so past
/// this many bytes of cell text the grid reads cells that are not there.
const ARENA_LIMIT: usize = u32::MAX as usize;

/// Appends `rows` to `set`, refusing a set whose cell text would pass `limit` bytes: the same
/// limit `append` itself checks, read here so a test can fail a query without filling 4 GiB.
fn append_rows(set: &mut ResultSet, rows: ResultSet, limit: usize) -> Result<(), CapacityError> {
    if set.text_bytes() + rows.text_bytes() > limit {
        return Err(CapacityError);
    }
    set.append(rows)
}

/// The set at `set_index` of `tab`, filling any gap before it with empty sets.
fn set_at(tab: &mut Tab, set_index: usize) -> &mut ResultSet {
    if set_index >= tab.sets.len() {
        tab.sets.resize_with(set_index + 1, ResultSet::default);
    }
    &mut tab.sets[set_index]
}

/// The set of `tab` that a slot of the results area draws: one of its own result sets, one of the
/// sets it pinned, and neither while its plans are on screen.
fn set_of(tab: &Tab, slot: ResultsTab) -> Option<&ResultSet> {
    match slot {
        ResultsTab::Set(index) => tab.sets.get(index),
        ResultsTab::Pinned(index) => tab.pinned.get(index).map(|(_, set)| set),
        ResultsTab::Plan => None,
    }
}

/// The slot of the results area a set of this kind draws in, and with it the slot its widths and
/// its open cell live in: the tab's own sets first, then the sets it pinned. Its plans have no
/// slot, and nothing asks for one while they are on screen.
fn slot_index(tab: &Tab, slot: ResultsTab) -> usize {
    match slot {
        ResultsTab::Set(index) => index,
        ResultsTab::Pinned(index) => tab.sets.len() + index,
        ResultsTab::Plan => 0,
    }
}

/// How many slots of the results area hold a set of `tab`.
fn slot_count(tab: &Tab) -> usize {
    tab.sets.len() + tab.pinned.len()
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

/// The editor's cursor in characters: where a name goes, and the range the cursor selects, low end
/// first whichever way it was dragged. The caret is the end of `buffer` while egui holds no cursor
/// for it, which is the case right after the buffer was replaced; no range while the cursor selects
/// nothing.
fn editor_caret(ui: &egui::Ui, buffer: &str) -> (usize, Option<(usize, usize)>) {
    let range = egui::text_edit::TextEditState::load(ui.ctx(), ui.make_persistent_id(EDITOR_ID))
        .and_then(|state| state.cursor.char_range());
    let Some(range) = range else {
        return (buffer.chars().count(), None);
    };
    let (primary, secondary) = (range.primary.index.0, range.secondary.index.0);
    (
        secondary,
        (primary != secondary).then(|| (primary.min(secondary), primary.max(secondary))),
    )
}

/// The byte of `buffer` where character `char` starts, its end past the last character.
fn byte_at(buffer: &str, char: usize) -> usize {
    buffer
        .char_indices()
        .nth(char)
        .map_or(buffer.len(), |(byte, _)| byte)
}

/// The text of `buffer` between the character indices `from` and `to`, which are in order.
fn chars_between(buffer: &str, from: usize, to: usize) -> &str {
    &buffer[byte_at(buffer, from)..byte_at(buffer, to)]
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
        self.drain_ai_events();
        self.drain_exports();
        self.drain_sorts();
        self.save_tabs_when_due();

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
        self.show_settings(ui);
        if self.session.server.is_none() {
            self.show_connections(ui);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_tabs();
        let _ = self.ai.commands.send(AiCommand::Shutdown);
        let _ = self.worker.commands.send(Command::Shutdown);
    }
}

mod ai;
mod connection;
mod export;
mod panels;
mod run;
mod sort;
mod view;

#[cfg(test)]
mod tests;
