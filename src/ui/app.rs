//! The application window: the panes, the connections it keeps open, and the threads behind them.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::CreationContext;

use crate::ai::runner::{self, AiCommand, AiHandle};
use crate::conn::config::DbKey;
use crate::db::catalog::{CatalogObject, Node};
use crate::db::protocol::Event;
use crate::db::worker::{self, WorkerHandle};
use crate::es::worker::EsHandle;
use crate::kv::worker::KvHandle;
use crate::model::aggregate::Aggregate;
use crate::model::export::ExportOptions;
use crate::model::plan::parse_showplan;
use crate::model::result::{CapacityError, ColumnMeta, ResultSet};
use crate::sql::script_as::ScriptAs;
use crate::store::ai::AiProvider;
use crate::store::db::{Store, StoreError};
use crate::store::favorites::TableRef;
use crate::store::history::DEFAULT_RETENTION_DAYS;
use crate::store::profiles::Profile;
use crate::store::secrets::{self, SecretError};
use crate::store::tabs::SavedTab;
use crate::ui::ai_panel::AiPanel;
use crate::ui::details_view::Details;
use crate::ui::editor::EditorAction;
use crate::ui::explorer::select_top_sql;
use crate::ui::grid::Selection;
use crate::ui::history::HistoryPanel;
use crate::ui::link::{Link, SessionSet};
use crate::ui::palette::{Palette, PaletteAction};
use crate::ui::password_prompt::PasswordPrompt;
use crate::ui::profiles::ProfileForm;
use crate::ui::run_gate::ConfirmDialog;
use crate::ui::session::Status;
use crate::ui::settings::Settings;
use crate::ui::tabs::{Tab, Tabs};
use crate::ui::theme;

use view::{CONNECTIONS_PANEL, SIDE_PANEL};

/// How long the app waits between two looks at the open tabs.
const TABS_SAVED_AFTER: Duration = Duration::from_secs(30);

/// The connection an app runs its tabs on when the open connection was made from a profile the
/// store has no row for yet.
pub(super) const NO_PROFILE: i64 = 0;

/// Where the app reads and writes profile passwords.
pub struct Keychain {
    /// Reads the password of a profile; None when it has none.
    pub password: fn(i64) -> Result<Option<String>, SecretError>,
    /// Stores the password of a profile.
    pub set_password: fn(i64, &str) -> Result<(), SecretError>,
    /// Removes the password of a profile.
    pub delete_password: fn(i64) -> Result<(), SecretError>,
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
    /// The details of the table or index the tab browses.
    Details,
}

/// What the open run-gate question was asked for: a run, or the plan of a run that really happens.
#[derive(Clone, Copy)]
enum Asked {
    Run,
    ActualPlan,
}

/// The question the run gate wants asked, what confirming it sends, and the connection and the tab
/// it was asked for: the answer goes back to that link and runs in that tab, whichever tab is on
/// screen when it is given.
struct Question {
    dialog: ConfirmDialog,
    asked: Asked,
    profile_id: i64,
    tab: u64,
}

/// A run the app asked for in a tab whose connection is not open: it goes out when that connection
/// is, in the tab that asked for it.
struct Pending {
    /// Tab the run was asked in.
    tab: u64,
    /// Profile of the connection that has to open first.
    profile_id: i64,
    /// The script to run.
    sql: String,
    /// None: a run; Some(actual): a plan request, estimated or of a run that really happens.
    plan: Option<bool>,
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

/// The window: connection bar, SQL editor tabs, result sets and status line, fed by one DB thread
/// per open connection.
pub struct App {
    /// The open connections, one per open profile, each with its own DB thread.
    links: Vec<Link>,
    /// Starts the DB thread of a connection the app opens: one per link, so two connections run
    /// their queries side by side.
    spawn_worker: Box<dyn FnMut() -> WorkerHandle>,
    /// Starts the Redis thread of a Redis connection the app opens, one per link.
    spawn_kv: Box<dyn FnMut() -> KvHandle>,
    /// Starts the Elasticsearch thread of an Elasticsearch connection the app opens, one per link.
    spawn_es: Box<dyn FnMut() -> EsHandle>,
    /// The AI thread: the commands it takes and the answers streaming back.
    ai: AiHandle,
    /// The editor tabs: each holds its own buffer, result sets, plans and pinned sets, and is
    /// bound to the connection it runs on.
    tabs: Tabs,
    /// Profiles, history and favorite tables; None when not even an in-memory store opened.
    store: Option<Store>,
    /// Why the store is not the file on disk; while it is set, the keychain is left alone.
    store_error: Option<String>,
    /// Why the last query was not recorded in the history, or the list not read.
    history_error: Option<String>,
    /// Why the starred tables could not be read or changed.
    favorites_error: Option<String>,
    /// The editor bar toggle that adds `"profile": true` to the searches of the next Elasticsearch runs.
    profile_search: bool,
    /// Why the last switch of a connection to another database failed.
    use_error: Option<String>,
    /// Why the confirm-before-write setting of the current database could not be read or written.
    settings_error: Option<String>,
    /// Why the open tabs could not be read from, or written back to, the store.
    tabs_error: Option<String>,
    /// Why the last run or plan request was refused.
    run_error: Option<String>,
    keychain: Keychain,
    /// The saved connections, as the store holds them: what the tree on the left lists.
    profiles: Vec<Profile>,
    /// Why a profile could not be read, saved, deleted or connected.
    profile_error: Option<String>,
    /// The profile the tree is having the user fill in: New, Edit or Duplicate.
    profile_form: Option<ProfileForm>,
    /// The profile that asks for its password because the keychain could not give it.
    password_prompt: Option<PasswordPrompt>,
    /// Passwords typed this run for profiles the keychain could not serve; never written anywhere.
    session_passwords: HashMap<i64, String>,
    /// The profile whose delete the app is asking about.
    deleting: Option<i64>,
    /// The filter box of the connections tree, kept by the app so it survives the frames.
    tree_filter: String,
    /// The mapping types the app asked for to search an index tab.
    index_fields: search::IndexFields,
    /// The details of the indices the app asked for, per connection.
    index_details: index_details::IndexDetailsStore,
    /// Why the connection of a profile could not be opened, shown under its row in the tree.
    connect_error: HashMap<i64, String>,
    /// The query log of the connection the tab on screen belongs to.
    history: HistoryPanel,
    /// The request the gate wants asked about, while its dialog is open.
    confirm: Option<Question>,
    /// The run a tab asked for while its connection was still opening.
    pending: Option<Pending>,
    /// The connection the tab on screen belongs to, as of the last look at the tabs: what the
    /// helpers that only read the app work from, refreshed by [`App::sync_active_tab`].
    active: Option<i64>,
    /// The profile whose panels and query log the window shows: the connection of the tab on
    /// screen, retired when another tab comes over.
    shown: Option<i64>,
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
    /// Whether the connections panel is folded away to its strip.
    connections_folded: bool,
    /// Whether the side panel is folded away to its strip.
    side_folded: bool,
    /// The quick object search of Ctrl+P.
    palette: Palette,
    /// Where the user's diagnostic scripts live: `<data dir>/diagnostics`; None reads only the
    /// bundled ones.
    diagnostics_dir: Option<std::path::PathBuf>,
    /// Char index in the buffer where a name from the search or an inserted AI block goes: the
    /// editor's cursor, as egui holds it for the buffer.
    insert_at: usize,
    /// The part of the buffer of the tab on screen its cursor selects: a range of characters, as
    /// egui held its cursor for the last frame the editor was drawn.
    editor_selection: Option<(usize, usize)>,
    /// Id of the table details the app last asked for.
    details_id: u64,
    /// Id of the definition the app last asked for; an answer under another id is stale.
    definition_id: u64,
    /// The script the app last asked for under `definition_id`: which script, and the database it names.
    script_request: Option<(ScriptAs, String)>,
    /// What the tab the last definition asked for is titled after.
    definition_title: Option<String>,
    /// Id of the everywhere search the app last started.
    search_id: u64,
    /// The text the definition being asked for is opened at, from the everywhere search.
    definition_find: Option<String>,
    /// The connection the last everywhere search ran on: the one its hits are opened on.
    search_profile: Option<i64>,
    /// The everywhere search that is running, if any.
    everywhere: Option<everywhere::Run>,
    /// Why the last definition was not shown: an object the catalog does not know, or the server
    /// refusing to read it.
    definition_error: Option<String>,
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
    /// The showplan documents behind the plans on screen, and the dialogs of the plan files.
    plan_files: plan_file::PlanFiles,
    /// The two plans set side by side in the results area, while a comparison is open.
    plan_compare: Option<plan_compare::Compare>,
    /// The window that compares the schemas of two databases.
    schema_compare: crate::ui::schema_compare::SchemaCompare,
    /// The prompt that explains a plan, shown until the user sends or drops it.
    plan_prompt: Option<plan_ai::PlanPrompt>,
    /// The script the result sets of the tab on screen came from; an `INSERT` export names its
    /// table after it.
    query_sql: Option<String>,
    /// The cell the viewer shows, per slot of the tab on screen.
    cell: Vec<Option<Selection>>,
    /// The far corner of the block selected from that cell, per slot of the tab on screen.
    extent: Vec<Option<Selection>>,
    /// The aggregate of the selected block the status line shows: what it was asked for and, once the
    /// thread answers, what it found.
    aggregate: Option<(aggregate::Asking, Option<Aggregate>)>,
    aggregate_tx: Sender<aggregate::Answer>,
    aggregate_rx: Receiver<aggregate::Answer>,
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
    /// The local filter box of the results area, open or not. It belongs to the window, not to a tab:
    /// its text filters whichever result set is on screen, and the box stays open as the user moves
    /// between tabs.
    filter_box: Option<filter::FilterBox>,
    /// The filter the app waits on, the rows the last one kept, and the channel its thread reports
    /// back on.
    filtering: Option<filter::Asking>,
    filtered: Option<filter::Answer>,
    /// The filter the box asks for and when it first did, kept until the text has stood still, and
    /// the flag that stops the thread of the filter it replaces.
    filter_wait: Option<(filter::Asking, Instant)>,
    filter_cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    filter_tx: Sender<filter::Answer>,
    filter_rx: Receiver<filter::Answer>,
    /// How many filter answers the app took in.
    filter_serial: u64,
    /// Where the app asks for the file an export writes to.
    dialog: export::Dialog,
    /// The fidelity options the export menu sets, applied to every file written.
    export_options: ExportOptions,
    /// Why a copy did not put the set on the clipboard.
    copy_error: Option<String>,
}

impl App {
    /// Starts a DB thread for every connection the app opens, each asking the window for a repaint
    /// whenever it sends an event, and opens the store the profiles and history live in.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let (store, mut store_error) = open_store(Store::open_default);
        if let Some(Err(error)) = store.as_ref().map(|store| store.prune_history(now_ms())) {
            store_error.get_or_insert(format!("the old history is not pruned: {error}"));
        }
        Self::start(&cc.egui_ctx, store, store_error, Keychain::default())
    }

    /// The app on `store` and `keychain`, its threads asking `ctx` for a repaint; installs the theme.
    pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> Self {
        Self::start(ctx, Some(store), None, keychain)
    }

    /// The app on handles the caller spawns, with no thread, network or file of its own: what the
    /// performance suite measures a frame of.
    #[doc(hidden)]
    pub fn with_spawners(
        spawn_worker: Box<dyn FnMut() -> WorkerHandle>,
        spawn_kv: Box<dyn FnMut() -> KvHandle>,
        spawn_es: Box<dyn FnMut() -> EsHandle>,
        ai: AiHandle,
        store: Option<Store>,
        keychain: Keychain,
    ) -> Self {
        Self::with_worker(spawn_worker, spawn_kv, spawn_es, ai, store, None, keychain)
    }

    /// Installs the theme and starts the AI thread; every connection the app opens later gets its
    /// own thread, asking `ctx` for a repaint.
    fn start(
        ctx: &egui::Context,
        store: Option<Store>,
        store_error: Option<String>,
        keychain: Keychain,
    ) -> Self {
        theme::install(ctx);
        let worker_ctx = ctx.clone();
        let kv_ctx = ctx.clone();
        let es_ctx = ctx.clone();
        let ai_ctx = ctx.clone();
        let mut app = Self::with_worker(
            Box::new(move || {
                worker::spawn({
                    let ctx = worker_ctx.clone();
                    move || ctx.request_repaint()
                })
            }),
            Box::new(move || {
                crate::kv::worker::spawn({
                    let ctx = kv_ctx.clone();
                    move || ctx.request_repaint()
                })
            }),
            Box::new(move || {
                crate::es::worker::spawn({
                    let ctx = es_ctx.clone();
                    move || ctx.request_repaint()
                })
            }),
            runner::spawn(move || ai_ctx.request_repaint()),
            store,
            store_error,
            keychain,
        );
        app.diagnostics_dir = crate::diag::user_dir();
        app
    }

    /// The app around the `ai` thread, on `store` and the reason it is not the file, spawning every
    /// connection it opens on a thread of its own for its profile's engine. Its tabs and providers are the ones the store saved; none of its connections
    /// is open yet.
    fn with_worker(
        spawn_worker: Box<dyn FnMut() -> WorkerHandle>,
        spawn_kv: Box<dyn FnMut() -> KvHandle>,
        spawn_es: Box<dyn FnMut() -> EsHandle>,
        ai: AiHandle,
        store: Option<Store>,
        store_error: Option<String>,
        keychain: Keychain,
    ) -> Self {
        let (export_tx, export_rx) = std::sync::mpsc::channel();
        let (sort_tx, sort_rx) = std::sync::mpsc::channel();
        let (filter_tx, filter_rx) = std::sync::mpsc::channel();
        let (aggregate_tx, aggregate_rx) = std::sync::mpsc::channel();
        let (mut tabs, tabs_error) = open_tabs(store.as_ref());
        let (ai_providers, ai_error) = open_ai_providers(store.as_ref());
        let saved_tabs = tabs.saved();
        let folded = |name: &str| {
            store
                .as_ref()
                .and_then(|store| store.panel_collapsed(name).ok())
                .unwrap_or(false)
        };
        let (connections_folded, side_folded) = (folded(CONNECTIONS_PANEL), folded(SIDE_PANEL));
        let mut settings = Settings::new(ai_providers.clone());
        settings.history_retention_days = store
            .as_ref()
            .and_then(|store| store.history_retention_days().ok())
            .unwrap_or(DEFAULT_RETENTION_DAYS);
        let results_of = tabs.active().id;
        let mut app = Self {
            links: Vec::new(),
            spawn_worker,
            spawn_kv,
            spawn_es,
            ai,
            tabs,
            store,
            store_error,
            history_error: None,
            keychain,
            profiles: Vec::new(),
            profile_error: None,
            profile_form: None,
            password_prompt: None,
            session_passwords: HashMap::new(),
            deleting: None,
            tree_filter: String::new(),
            index_fields: search::IndexFields::default(),
            index_details: index_details::IndexDetailsStore::default(),
            connect_error: HashMap::new(),
            history: HistoryPanel::new(),
            favorites_error: None,
            profile_search: false,
            use_error: None,
            settings_error: None,
            tabs_error,
            run_error: None,
            confirm: None,
            pending: None,
            active: None,
            shown: None,
            ai_panel: AiPanel::new(),
            ai_providers,
            ai_error,
            ai_request_id: 0,
            settings,
            settings_open: false,
            side: Side::default(),
            connections_folded,
            side_folded,
            palette: Palette::new(),
            diagnostics_dir: None,
            insert_at: 0,
            editor_selection: None,
            details_id: 0,
            script_request: None,
            definition_id: 0,
            definition_title: None,
            search_id: 0,
            definition_find: None,
            search_profile: None,
            everywhere: None,
            definition_error: None,
            tab: ResultsTab::Set(0),
            results_of,
            widths: Vec::new(),
            append_limit: ARENA_LIMIT,
            plan_error: None,
            plan_files: plan_file::PlanFiles::default(),
            plan_compare: None,
            schema_compare: Default::default(),
            plan_prompt: None,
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
            filter_box: None,
            filtering: None,
            filtered: None,
            filter_wait: None,
            filter_cancel: std::sync::Arc::default(),
            filter_tx,
            filter_rx,
            filter_serial: 0,
            extent: Vec::new(),
            aggregate: None,
            aggregate_tx,
            aggregate_rx,
            dialog: export::Dialog::default(),
            export_options: ExportOptions::default(),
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

    /// Hands every event that arrived since the last frame to the link that sent it: the tree first,
    /// then the tab that ran its query and the state of its connection. Every link drains its own
    /// channel, so the rows of a query on one connection are read while another runs its own. A
    /// channel whose thread is gone ends its link after the events it still held.
    fn drain_events(&mut self) {
        let mut arrived: Vec<(i64, Event)> = Vec::new();
        let mut stopped: Vec<i64> = Vec::new();
        for link in &self.links {
            loop {
                match link.events().try_recv() {
                    Ok(event) => arrived.push((link_id(link), event)),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        stopped.push(link_id(link));
                        break;
                    }
                }
            }
        }
        for (profile_id, event) in arrived {
            self.apply_event(profile_id, event);
        }
        for profile_id in stopped {
            self.channel_closed(profile_id);
        }
    }

    /// Answers one event of `profile_id`: nothing when its link closed earlier in the same frame.
    fn apply_event(&mut self, profile_id: i64, event: Event) {
        if self.link_index(profile_id).is_none() {
            return;
        }
        let event = self.explain_failure(profile_id, event);
        let Some(event) = self.index_details.apply(profile_id, event) else {
            return;
        };
        // A connection that names itself is only ready to run once its session has taken that
        // answer, which happens below: the DB thread sends `Connected` and `ContextChanged` in one
        // go, so the run waiting for this connection is asked for after the session moved.
        let names_itself = matches!(&event, Event::Connected { .. } | Event::ContextChanged(_));
        let connected = matches!(&event, Event::Connected { .. });
        match event {
            // The tree answers the asks of its own nodes; the databases it lists carry the
            // confirm-before-write settings its menus show.
            Event::Explored {
                node: Node::Databases,
                ref items,
                ..
            } => {
                if self
                    .link_mut(profile_id)
                    .is_some_and(|link| link.tree.apply(&event))
                {
                    self.show_confirm_writes_of(profile_id, items);
                    return;
                }
            }
            Event::Explored { .. } | Event::ExploreFailed { .. } => {
                if self
                    .link_mut(profile_id)
                    .is_some_and(|link| link.tree.apply(&event))
                {
                    return;
                }
            }
            // A catalog answer names the database it was read from, which need not be the one
            // queries run in now: a switch that came between the ask and the answer would
            // otherwise file these objects under the database the user switched to.
            Event::Catalog {
                ref database,
                objects,
            } => {
                self.file_catalog(profile_id, database, objects);
                return;
            }
            Event::Definition { request_id, text } => {
                if request_id == self.definition_id {
                    self.show_definition(profile_id, text);
                }
                return;
            }
            Event::DefinitionFailed {
                request_id,
                message,
            } => {
                if request_id == self.definition_id {
                    self.definition_error = Some(message);
                }
                return;
            }
            Event::Schema {
                request_id,
                objects,
            } => {
                self.schema_compare.file(request_id, Ok(objects));
                return;
            }
            Event::SchemaFailed {
                request_id,
                message,
            } => {
                self.schema_compare.file(request_id, Err(message));
                return;
            }
            Event::SearchHits {
                request_id,
                database,
                hits,
            } => {
                self.search_answered(profile_id, request_id, database, Ok(hits));
                return;
            }
            Event::SearchFailed {
                request_id,
                database,
                message,
            } => {
                self.search_answered(profile_id, request_id, database, Err(message));
                return;
            }
            Event::ScriptSubject {
                request_id,
                subject,
            } => {
                self.show_script(profile_id, request_id, Ok(*subject));
                return;
            }
            Event::ScriptSubjectFailed {
                request_id,
                message,
            } => {
                self.show_script(profile_id, request_id, Err(message));
                return;
            }
            Event::TableDetails {
                request_id,
                details,
            } => {
                self.file_details(request_id, Details::Ready(details));
                return;
            }
            Event::TableDetailsFailed {
                request_id,
                message,
            } => {
                self.file_details(request_id, Details::Failed(message));
                return;
            }
            // A result set belongs to the tab that ran the query: it opens there whichever tab the
            // user is looking at, and a tab the user closed drops it.
            Event::ResultStarted {
                query_id,
                set_index,
                ref columns,
            } => {
                self.begin_set(profile_id, query_id, set_index, columns);
                return;
            }
            Event::Rows {
                query_id,
                set_index,
                rows,
            } => {
                self.add_rows(profile_id, query_id, set_index, rows);
                return;
            }
            // The plans belong to the tab that asked for them: one of a query the user replaced
            // would take the results of the tab now on screen.
            Event::Plan { query_id, xml } => {
                self.show_plans(profile_id, query_id, xml);
                return;
            }
            Event::ConnectFailed { ref message } => {
                self.profile_error = Some(message.clone());
                self.connect_error.insert(profile_id, message.clone());
                self.close_link(profile_id);
                return;
            }
            Event::Connected { .. } => {
                self.profile_error = None;
                self.connect_error.remove(&profile_id);
                if self.is_active(profile_id) {
                    self.use_error = None;
                    self.settings_error = None;
                    self.definition_error = None;
                }
                self.retire_run_state(profile_id);
                if let Some(link) = self.link_mut(profile_id) {
                    link.session_set = SessionSet::default();
                    link.tree.reset();
                }
                self.index_fields.forget(profile_id);
                self.index_details.forget(profile_id);
                self.request_databases(profile_id);
            }
            Event::Disconnected => {
                self.profile_error = None;
                self.close_link(profile_id);
                return;
            }
            Event::ContextChanged(ref key) => {
                // What the window shows belongs to the connection of the tab on screen: a
                // connection running in the background keeps its log, its stars and its failures to
                // itself, and takes the tree and the panel no further than its own link.
                let on_screen = self.is_active(profile_id);
                if on_screen {
                    self.use_error = None;
                }
                // The question names the database its script runs in, so it goes with the database
                // it was asked for; answering it after a switch would run the script somewhere the
                // user never agreed to.
                self.drop_question_of(profile_id);
                self.load_confirm_writes(profile_id, key);
                if on_screen {
                    let loaded = self.read_history(key);
                    self.set_history(loaded);
                }
                self.reload_favorites(profile_id, &key.server_name);
                self.request_catalog(profile_id, key);
            }
            Event::UseFailed {
                ref database,
                ref message,
            } => {
                // A catalog the DB thread could not read is reported as a database this connection
                // cannot read, so the ask goes back on the table.
                let was_pending = self.link(profile_id).is_some_and(|link| {
                    link.catalog_pending
                        .as_ref()
                        .is_some_and(|pending| pending.database == *database)
                });
                if was_pending && let Some(link) = self.link_mut(profile_id) {
                    link.catalog_pending = None;
                }
                if self.is_active(profile_id) {
                    self.use_error = Some(format!("cannot use {database}: {message}"));
                }
            }
            Event::QueryDone {
                query_id,
                elapsed,
                total_rows,
            } => {
                self.finish_tab(
                    profile_id,
                    query_id,
                    Status::Done {
                        rows: total_rows,
                        elapsed,
                    },
                );
            }
            Event::QueryFailed {
                query_id,
                ref message,
            } => {
                // A cancel drops the socket and opens a fresh server session: its options are gone.
                if let Some(link) = self.link_mut(profile_id)
                    && link.cancelling
                {
                    link.session_set = SessionSet::default();
                }
                self.finish_tab(profile_id, query_id, Status::Failed(message.clone()));
            }
            // A scan answer belongs to the key tree of its own connection.
            Event::KeysScanned { .. } | Event::ScanFailed { .. } => {
                if let Some(link) = self.link_mut(profile_id) {
                    link.tree.apply(&event);
                }
                return;
            }
            // A listing answer belongs to the index tree of its own connection.
            Event::EsListed { .. } | Event::EsListFailed { .. } => {
                self.index_fields.apply(profile_id, &event);
                if let Some(link) = self.link_mut(profile_id) {
                    link.tree.apply(&event);
                }
                return;
            }
            Event::Health(_) | Event::HealthFailed(_) => {
                self.apply_health(profile_id, event);
                return;
            }
        }
        if let Some(link) = self.link_mut(profile_id) {
            link.session.apply(event);
            if !link.session.is_running() {
                link.cancelling = false;
            }
        }
        if connected {
            self.restart_health(profile_id);
        }
        if names_itself {
            self.run_pending();
        }
    }

    /// Files the objects of one catalog answer under the database they were read from.
    fn file_catalog(&mut self, profile_id: i64, database: &str, objects: Vec<CatalogObject>) {
        let key = self.link(profile_id).and_then(|link| {
            link.session.context.as_ref().map(|context| DbKey {
                server_name: context.server_name.clone(),
                database: database.to_owned(),
            })
        });
        if let Some(link) = self.link_mut(profile_id) {
            link.catalog_pending = None;
            if let Some(key) = key {
                link.catalog.insert(key, objects);
            }
        }
    }

    /// The tab still streaming `query_id` of `profile_id`, unless it gave up on that query itself.
    fn streaming(&mut self, profile_id: i64, query_id: u64) -> Option<&mut Tab> {
        self.tabs
            .running(profile_id, query_id)
            .filter(|tab| matches!(tab.status, Status::Running { .. }))
    }

    /// Opens a result set of the running query in the tab that ran it.
    fn begin_set(
        &mut self,
        profile_id: i64,
        query_id: u64,
        set_index: usize,
        columns: &[ColumnMeta],
    ) {
        if let Some(tab) = self.streaming(profile_id, query_id) {
            *set_at(tab, set_index) = ResultSet::new(columns.to_vec());
        }
    }

    /// Appends a chunk to the set of the tab that ran its query and counts its rows in that tab's
    /// status: a tab the user closed takes none, and a set whose cell text no longer fits fails the
    /// query in that tab, where the grid would otherwise read cells past the end of the arena.
    fn add_rows(&mut self, profile_id: i64, query_id: u64, set_index: usize, rows: ResultSet) {
        // The chunk goes to the tab that ran the query; the session counts its rows by the rule of
        // its own reducer — the latest query, still running — taken from the chunk before it moves,
        // so a chunk whose tab the user closed is counted too and one of a query the session no
        // longer runs is counted nowhere.
        let counted = self
            .link(profile_id)
            .is_some_and(|link| query_id == link.session.query_id && link.session.is_running());
        let limit = self.append_limit;
        let received = rows.row_count() as u64;
        if let Some(tab) = self.streaming(profile_id, query_id) {
            let set = set_at(tab, set_index);
            if set.columns().is_empty() {
                // A chunk that arrived without a `ResultStarted` brings its own columns, where
                // `append` would shift its offsets against a column count that is not its own.
                *set = rows;
            } else if let Err(CapacityError) = append_rows(set, rows, limit) {
                let message = "result too large".to_owned();
                tab.status = Status::Failed(message.clone());
                if let Some(link) = self.link_mut(profile_id) {
                    link.session.status = Status::Failed(message);
                }
                self.tabs.finish(profile_id);
                return;
            }
            if let Status::Running { rows } = &mut tab.status {
                *rows += received;
            }
        }
        if counted
            && let Some(link) = self.link_mut(profile_id)
            && let Status::Running { rows: seen } = &mut link.session.status
        {
            *seen += received;
        }
    }

    /// Ends the query of `profile_id` in the tab that ran it, whichever tab is on screen, and stops
    /// its events; a tab that gave up on the query itself keeps the failure it found.
    fn finish_tab(&mut self, profile_id: i64, query_id: u64, status: Status) {
        if let Some(tab) = self.tabs.running(profile_id, query_id) {
            if matches!(tab.status, Status::Running { .. }) {
                tab.status = status;
            }
            self.tabs.finish(profile_id);
        }
    }

    /// Files the plans a query reported in the tab that asked for them: every showplan document
    /// through the parser, one entry per statement. The first document the parser refuses says so
    /// in the status line, and the plans that did parse stay on screen.
    fn show_plans(&mut self, profile_id: i64, query_id: u64, xml: Vec<String>) {
        let active = self.tabs.active().id;
        let Some(tab) = self.tabs.running(profile_id, query_id) else {
            return;
        };
        let on_screen = tab.id == active;
        let mut parsed = Vec::new();
        let mut refused: Option<String> = None;
        for document in &xml {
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
        let id = tab.id;
        self.plan_files
            .keep(id, xml.into_iter().map(String::into_bytes).collect());
        if !on_screen {
            return;
        }
        self.plan_error = refused;
        if !tab.plans.is_empty() {
            self.tab = ResultsTab::Plan;
        }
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

    /// The objects of the database the tab on screen runs its queries in: what completion, quick
    /// search and go-to-definition work from, empty while the server has not answered for it.
    pub(super) fn catalog_objects(&self) -> &[CatalogObject] {
        cached_objects(self.active, &self.links)
    }

    /// The query id the connection of the tab on screen last ran under, 0 while it is not open.
    pub(super) fn active_query_id(&self) -> u64 {
        self.active_link().map_or(0, |link| link.session.query_id)
    }

    /// The search of the current frame: Cmd/Ctrl+P opens it over the objects of the database the tab on
    /// screen runs its queries in, and what it chose is carried out. A tab of an engine the search
    /// does not cover has no objects to search, so its Cmd/Ctrl+P asks for nothing.
    pub(super) fn show_search(&mut self, ui: &egui::Ui) {
        self.sync_active_tab();
        if !self.tab_caps().palette {
            return;
        }
        let ctx = ui.ctx();
        if ctx.input_mut(|input| {
            input.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::F,
            )
        }) {
            self.cancel_everywhere();
            self.palette.open_everywhere();
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::P)) {
            self.cancel_everywhere();
            self.palette.open();
            let titles = self.diagnostic_titles();
            self.palette.set_diagnostics(titles);
        }
        let chosen = self
            .palette
            .show(ctx, cached_objects(self.active, &self.links));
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
                let Some(profile_id) = self.sync_active_tab() else {
                    return;
                };
                if let Some(database) = self.current_database() {
                    self.request_definition(profile_id, &database, &schema, &name);
                }
            }
            PaletteAction::Search {
                term,
                all_databases,
            } => self.start_everywhere(&term, all_databases),
            PaletteAction::CancelSearch => self.cancel_everywhere(),
            PaletteAction::OpenHit {
                database,
                schema,
                name,
                term,
            } => {
                let Some(profile_id) = self.search_profile else {
                    return;
                };
                self.cancel_everywhere();
                self.request_definition(profile_id, &database, &schema, &name);
                self.definition_find = Some(term);
            }
            PaletteAction::InsertName(name) => self.insert_at_cursor(&name),
            PaletteAction::Diagnostic(title) => self.open_diagnostic(&title),
        }
    }
}

/// The profile id a link is keyed by: the id of its profile, [`NO_PROFILE`] for a profile the store
/// has no row for yet.
fn link_id(link: &Link) -> i64 {
    link.profile.id.unwrap_or(NO_PROFILE)
}

/// The objects cached for the connection of `active`, borrowed from `links` alone so the editor and
/// the search can be drawn beside them.
fn cached_objects(active: Option<i64>, links: &[Link]) -> &[CatalogObject] {
    links
        .iter()
        .find(|link| Some(link_id(link)) == active)
        .map(|link| objects_of(&link.catalog, link.session.context.as_ref()))
        .unwrap_or_default()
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

/// The AI providers the store holds, and why it could not be read.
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
        ResultsTab::Plan | ResultsTab::Details => None,
    }
}

/// The slot of the results area a set of this kind draws in, and with it the slot its widths and
/// its open cell live in: the tab's own sets first, then the sets it pinned. Its plans have no
/// slot, and nothing asks for one while they are on screen.
fn slot_index(tab: &Tab, slot: ResultsTab) -> usize {
    match slot {
        ResultsTab::Set(index) => index,
        ResultsTab::Pinned(index) => tab.sets.len() + index,
        ResultsTab::Plan | ResultsTab::Details => 0,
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
        self.drain_filters();
        self.drain_aggregates();
        self.save_tabs_when_due();
        self.tick_health(ui.ctx());

        self.open_dropped_plans(ui.ctx());
        self.forget_closed_plans();
        egui::Panel::top("menu").show(ui, |ui| self.show_menu(ui));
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
        self.show_schema_compare(ui.ctx());
        self.show_plan_prompt(ui.ctx());
        self.show_profile_form(ui.ctx());
        self.show_delete_question(ui.ctx());
        self.show_password_prompt(ui.ctx());
    }

    /// Ends every open connection's DB thread, so a window that closes leaves no thread behind.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_tabs();
        let _ = self.ai.commands.send(AiCommand::Shutdown);
        for link in &self.links {
            link.backend.shutdown();
        }
    }
}

mod aggregate;
mod ai;
mod connection;
mod details;
mod diag;
mod everywhere;
mod export;
mod filter;
mod follow;
mod health;
mod index_details;
mod panels;
mod plan_ai;
mod plan_compare;
mod plan_file;
mod run;
mod schema_compare;
mod script_pieces;
mod search;
mod sort;
mod view;

#[cfg(test)]
mod tests;
