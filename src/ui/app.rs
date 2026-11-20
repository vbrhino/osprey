//! The application window: the panes, the connections it keeps open, and the threads behind them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use eframe::CreationContext;

use crate::ai::runner::{self, AiCommand, AiHandle};
use crate::clock::now_ms;
use crate::conn::config::DbKey;
use crate::db::catalog::{CatalogObject, Node};
use crate::db::protocol::Event;
use crate::db::worker::{self, WorkerHandle};
use crate::es::worker::EsHandle;
use crate::kv::worker::KvHandle;
use crate::model::aggregate::Aggregate;
use crate::model::export::ExportOptions;
use crate::model::format::CellFormat;
use crate::model::plan::parse_showplan;
use crate::model::result::{CapacityError, ColumnMeta, ResultSet};
use crate::pulsar::worker::PulsarHandle;
use crate::sql::script_as::ScriptAs;
use crate::store::ai::AiProvider;
use crate::store::db::{Store, StoreError};
use crate::store::favorites::TableRef;
use crate::store::history::DEFAULT_RETENTION_DAYS;
use crate::store::profiles::Profile;
use crate::store::secrets::{self, SecretError};
use crate::store::settings::{
    DEFAULT_ROW_LIMIT, DEFAULT_SLOW_ROWS, DEFAULT_VALUE_PANE_WIDTH, Preferences,
};
use crate::store::tabs::SavedTab;
use crate::ui::ai_panel::AiPanel;
use crate::ui::conn_tree;
use crate::ui::details_view::Details;
use crate::ui::editor::EditorAction;
use crate::ui::explorer::{GROUPED_KINDS, KindChips, select_top_sql};
use crate::ui::grid::{Forms, Selection};
use crate::ui::history::HistoryPanel;
use crate::ui::link::{Link, SessionSet};
use crate::ui::palette::{Palette, PaletteAction};
use crate::ui::password_prompt::PasswordPrompt;
use crate::ui::profiles::ProfileForm;
use crate::ui::run_gate::ConfirmDialog;
use crate::ui::session::Status;
use crate::ui::settings::Settings;
use crate::ui::tabs::{Tab, TabMessage, Tabs};
use crate::ui::theme;

use panels::{hold_keys_for_modal, release_keys};
use view::{CONNECTIONS_PANEL, SIDE_PANEL, VALUE_PANEL};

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
    /// What the server said besides rows while the query of the tab ran, with the `STATISTICS` summary.
    Messages,
    /// The details of the table or index the tab browses.
    Details,
}

/// What the open run-gate question was asked for: a run, or the plan of a run that really happens.
#[derive(Clone, Copy)]
enum Asked {
    Run,
    ActualPlan,
    Kill,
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
    /// Starts the Pulsar thread of a Pulsar connection the app opens, one per link.
    spawn_pulsar: Box<dyn FnMut() -> PulsarHandle>,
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
    /// Why the tables and views opened last could not be read or changed.
    recents_error: Option<String>,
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
    /// The store the user chose for passwords, the vault and the dialogs around them.
    secrets: passwords::Secrets,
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
    /// Profiles whose typed password goes to the chosen store once their connection opened.
    save_when_open: HashSet<i64>,
    /// The profile whose delete the app is asking about.
    deleting: Option<i64>,
    /// The filter box of the connections tree, kept by the app so it survives the frames.
    tree_filter: String,
    /// The connections panel on the left: the listing of the saved profiles, kept between frames.
    connections: conn_tree::Panel,
    /// How often the saved profiles were read back: the connections panel lists them again when
    /// this changes.
    profiles_revision: u64,
    /// What the Preferences menu sets, as the store saved it; every choice applies at once.
    preferences: Preferences,
    /// Which kinds the grouped view's chip row lights; one choice for the app, kept this session.
    tree_kinds: KindChips,
    /// The mapping types the app asked for to search an index tab.
    index_fields: search::IndexFields,
    /// The details of the indices the app asked for, per connection.
    index_details: index_details::IndexDetailsStore,
    /// What the index tabs draw and what the store keeps of that, per tab and per index.
    index_views: views::IndexViews,
    /// Why the view of an index could not be read from, or written back to, the store.
    index_view_error: Option<String>,
    /// Why the connection of a profile could not be opened, shown under its row in the tree.
    connect_error: HashMap<i64, String>,
    /// The query log of the connection the tab on screen belongs to.
    history: HistoryPanel,
    /// The request the gate wants asked about, while its dialog is open.
    confirm: Option<Question>,
    /// The run a tab asked for while its connection was still opening.
    pending: Option<Pending>,
    /// The script running on several connections, until every tab of it is done.
    run_on: Option<run_on::RunOn>,
    /// The window that picks the connections of a run on several.
    run_on_picker: Option<run_on::Picker>,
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
    /// Whether the value pane beside the grid is folded away to its strip.
    value_folded: bool,
    /// Width of the value pane, the one the store saved and the user drags.
    value_width: f32,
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
    /// Id of the table facts the slow guard last asked for.
    slow_id: u64,
    /// The tables the user asked not to be asked about again this session, by connection.
    slow_ok: HashSet<run::SlowTable>,
    /// Id of the readers of a stream's consumer group the app last asked for.
    readers_id: u64,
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
    /// The tabs that run their script again every so often, by tab id.
    refreshes: refresh::Refreshes,
    /// Why the last definition was not shown: an object the catalog does not know, or the server
    /// refusing to read it.
    definition_error: Option<String>,
    /// Which part of the tab on screen its results area shows.
    tab: ResultsTab,
    /// Id of the tab `tab`, `widths`, `cell` and `query_sql` belong to: another tab on screen
    /// retires them with it.
    results_of: u64,
    widths: Vec<Vec<f32>>,
    /// The display forms the grid of each slot built: a cell whose text needs a transform gets one
    /// per result set, not per frame.
    forms: Vec<Forms>,
    /// The cell format `widths` was sampled for: another format draws wider and narrower cells, so
    /// the sample starts over.
    width_formats: CellFormat,
    /// Bytes of cell text a set may hold before its query fails: `ARENA_LIMIT`, the largest arena
    /// the grid can read. A test sets a smaller one to reach that failure without filling 4 GiB.
    append_limit: usize,
    /// The runs held at their row allowance, by profile id.
    paused: BTreeMap<i64, paused::Pause>,
    /// Counts the rows of a paused run on a connection of its own.
    count_rows: paused::CountRows,
    /// Whether the next runs send `SET STATISTICS IO, TIME ON` with the script.
    io_time: bool,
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
    /// The script waiting for the values of its parameters.
    param_prompt: Option<params::ParamPrompt>,
    /// The window that takes a pasted bind log, while it is open.
    binds_prompt: Option<params::BindsPrompt>,
    /// The values typed for the parameters of each script, by script text.
    param_memory: HashMap<String, HashMap<String, String>>,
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
    /// The export and import of profiles files.
    transfer: transfer::Transfer,
}

/// The thread spawners an app opens its connections on, one per engine.
struct Spawners {
    /// Spawns the SQL Server thread of a SQL Server connection.
    worker: Box<dyn FnMut() -> WorkerHandle>,
    /// Spawns the Redis thread of a Redis connection.
    kv: Box<dyn FnMut() -> KvHandle>,
    /// Spawns the Elasticsearch thread of an Elasticsearch connection.
    es: Box<dyn FnMut() -> EsHandle>,
    /// Spawns the Pulsar thread of a Pulsar connection.
    pulsar: Box<dyn FnMut() -> PulsarHandle>,
}

impl App {
    /// Starts a DB thread for every connection the app opens, each asking the window for a repaint
    /// whenever it sends an event, and opens the store the profiles and history live in.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let (store, store_error) = open_store(Store::open_default);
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
        spawn_pulsar: Box<dyn FnMut() -> PulsarHandle>,
        ai: AiHandle,
        store: Option<Store>,
        keychain: Keychain,
    ) -> Self {
        Self::with_worker(
            Spawners {
                worker: spawn_worker,
                kv: spawn_kv,
                es: spawn_es,
                pulsar: spawn_pulsar,
            },
            ai,
            store,
            None,
            keychain,
        )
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
        ctx.options_mut(|options| options.quit_shortcuts.clear());
        let worker_ctx = ctx.clone();
        let kv_ctx = ctx.clone();
        let es_ctx = ctx.clone();
        let pulsar_ctx = ctx.clone();
        let ai_ctx = ctx.clone();
        let mut app = Self::with_worker(
            Spawners {
                worker: Box::new(move || {
                    worker::spawn({
                        let ctx = worker_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                kv: Box::new(move || {
                    crate::kv::worker::spawn({
                        let ctx = kv_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                es: Box::new(move || {
                    crate::es::worker::spawn({
                        let ctx = es_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                pulsar: Box::new(move || {
                    crate::pulsar::worker::spawn({
                        let ctx = pulsar_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
            },
            runner::spawn(move || ai_ctx.request_repaint()),
            store,
            store_error,
            keychain,
        );
        // the text size the store saved, before the first frame is laid out
        app.apply_text_size(ctx);
        app.diagnostics_dir = crate::diag::user_dir();
        app.welcome_if_unchosen();
        app
    }

    /// The app around the `ai` thread, on `store` and the reason it is not the file, spawning every
    /// connection it opens on a thread of its own for its profile's engine. Its tabs and providers
    /// are the ones the store saved, and so are the connections it starts out with.
    fn with_worker(
        spawners: Spawners,
        ai: AiHandle,
        store: Option<Store>,
        store_error: Option<String>,
        keychain: Keychain,
    ) -> Self {
        let (export_tx, export_rx) = std::sync::mpsc::channel();
        let (sort_tx, sort_rx) = std::sync::mpsc::channel();
        let (filter_tx, filter_rx) = std::sync::mpsc::channel();
        let (aggregate_tx, aggregate_rx) = std::sync::mpsc::channel();
        if let Some(store) = &store {
            // Housekeeping: a store that cannot prune is still a usable store.
            for failure in prune_store(store) {
                eprintln!("{failure}");
            }
        }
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
        let value_folded = folded(VALUE_PANEL);
        let value_width = store
            .as_ref()
            .and_then(|store| store.value_pane_width().ok())
            .unwrap_or(DEFAULT_VALUE_PANE_WIDTH);
        let preferences = store
            .as_ref()
            .and_then(|store| store.preferences().ok())
            .unwrap_or_default();
        let mut settings = Settings::new(ai_providers.clone());
        settings.history_retention_days = store
            .as_ref()
            .and_then(|store| store.history_retention_days().ok())
            .unwrap_or(DEFAULT_RETENTION_DAYS);
        settings.row_limit = store
            .as_ref()
            .and_then(|store| store.row_limit().ok())
            .unwrap_or(DEFAULT_ROW_LIMIT);
        settings.slow_rows = store
            .as_ref()
            .and_then(|store| store.slow_rows().ok())
            .unwrap_or(DEFAULT_SLOW_ROWS);
        settings.set_snippets(
            store
                .as_ref()
                .and_then(|store| store.snippets().ok())
                .unwrap_or_default(),
        );
        let secrets = passwords::Secrets::new(store.as_ref(), store_error.is_some());
        settings.secret_store = secrets.store;
        let results_of = tabs.active().id;
        let mut app = Self {
            links: Vec::new(),
            spawn_worker: spawners.worker,
            spawn_kv: spawners.kv,
            spawn_es: spawners.es,
            spawn_pulsar: spawners.pulsar,
            ai,
            tabs,
            store,
            store_error,
            history_error: None,
            keychain,
            secrets,
            profiles: Vec::new(),
            profile_error: None,
            profile_form: None,
            password_prompt: None,
            session_passwords: HashMap::new(),
            save_when_open: HashSet::new(),
            deleting: None,
            tree_filter: String::new(),
            connections: conn_tree::Panel::default(),
            profiles_revision: 0,
            preferences,
            tree_kinds: GROUPED_KINDS,
            index_fields: search::IndexFields::default(),
            index_details: index_details::IndexDetailsStore::default(),
            index_views: views::IndexViews::default(),
            index_view_error: None,
            connect_error: HashMap::new(),
            history: HistoryPanel::new(),
            favorites_error: None,
            recents_error: None,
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
            value_folded,
            value_width,
            palette: Palette::new(),
            diagnostics_dir: None,
            insert_at: 0,
            editor_selection: None,
            details_id: 0,
            slow_id: 0,
            slow_ok: HashSet::new(),
            readers_id: 0,
            script_request: None,
            definition_id: 0,
            definition_title: None,
            search_id: 0,
            definition_find: None,
            search_profile: None,
            everywhere: None,
            definition_error: None,
            refreshes: refresh::Refreshes::new(),
            tab: ResultsTab::Set(0),
            results_of,
            widths: Vec::new(),
            forms: Vec::new(),
            width_formats: preferences.cell_format(),
            append_limit: ARENA_LIMIT,
            paused: BTreeMap::new(),
            count_rows: Box::new(|cfg, query, cancel, ctx| {
                crate::db::count::spawn(cfg, query, cancel, move || ctx.request_repaint())
            }),
            io_time: false,
            plan_error: None,
            plan_files: plan_file::PlanFiles::default(),
            plan_compare: None,
            schema_compare: Default::default(),
            plan_prompt: None,
            param_prompt: None,
            run_on: None,
            run_on_picker: None,
            binds_prompt: None,
            param_memory: HashMap::new(),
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
            transfer: transfer::Transfer::default(),
        };
        app.reload_profiles();
        app.reconnect_at_start();
        app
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
            let reveals = matches!(action, PaletteAction::Reveal { .. });
            self.apply_palette_action(action);
            if reveals {
                // the tree opens the branch on the frame after the ask, so it has to be asked to
                // draw one
                ctx.request_repaint();
            }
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
                if let Some(profile_id) = self.tabs.active().profile_id {
                    self.touch_recent(profile_id, &database, &table.schema, &table.name);
                }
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
            PaletteAction::Reveal { schema, name, kind } => {
                let Some(profile_id) = self.sync_active_tab() else {
                    return;
                };
                let Some(database) = self.current_database() else {
                    return;
                };
                if let Some(explorer) = self
                    .link_mut(profile_id)
                    .and_then(|link| link.tree.explorer_mut())
                {
                    explorer.reveal(&database, &schema, kind, &name, None);
                }
            }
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

/// Prunes what the store keeps without a bound of its own; one entry per table a failure left
/// alone, so the start says what it could not do and goes on without it.
fn prune_store(store: &Store) -> Vec<String> {
    let now = now_ms();
    let mut failed = Vec::new();
    for (table, pruned) in [
        ("history", store.prune_history(now)),
        ("index views", store.prune_index_views(now)),
    ] {
        if let Err(error) = pruned {
            failed.push(format!("{table} not pruned: {error}"));
        }
    }
    failed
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

/// The set of `tab` that a slot of the results area draws: one of its own result sets, one of the
/// sets it pinned, and neither while its plans are on screen.
fn set_of(tab: &Tab, slot: ResultsTab) -> Option<&Arc<ResultSet>> {
    match slot {
        ResultsTab::Set(index) => tab.sets.get(index),
        ResultsTab::Pinned(index) => tab.pinned.get(index).map(|(_, set)| set),
        ResultsTab::Plan | ResultsTab::Details | ResultsTab::Messages => None,
    }
}

/// The slot of the results area a set of this kind draws in, and with it the slot its widths and
/// its open cell live in: the tab's own sets first, then the sets it pinned. Its plans have no
/// slot, and nothing asks for one while they are on screen.
fn slot_index(tab: &Tab, slot: ResultsTab) -> usize {
    match slot {
        ResultsTab::Set(index) => index,
        ResultsTab::Pinned(index) => tab.sets.len() + index,
        ResultsTab::Plan | ResultsTab::Details | ResultsTab::Messages => 0,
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.drain_ai_events();
        self.drain_exports();
        self.drain_sorts();
        self.drain_filters();
        self.drain_aggregates();
        self.tick_refresh(ui.ctx());
        self.save_tabs_when_due();
        self.save_index_views_when_due(ui.ctx());
        self.tick_health(ui.ctx());

        let held = hold_keys_for_modal(ui.ctx());
        self.open_dropped_plans(ui.ctx());
        self.forget_closed_plans();
        self.forget_closed_index_views();
        egui::Panel::top("menu").show(ui, |ui| self.show_menu(ui));
        egui::Panel::top("connection").show(ui, |ui| self.show_connection(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.show_status(ui));
        self.show_cell_viewer(ui);
        self.show_panels(ui);
        let asked = self.show_console(ui);
        egui::CentralPanel::default().show(ui, |ui| self.show_results(ui));

        self.show_search(ui);

        match asked {
            Some(EditorAction::Run(sql)) => self.run_with_parameters(sql),
            Some(EditorAction::PasteWithBinds) => self.open_binds_prompt(),
            Some(EditorAction::Explain { sql, actual }) => self.explain(sql, actual),
            Some(EditorAction::GoToDefinition { schema, name }) => {
                self.go_to_definition(schema.as_deref(), &name);
            }
            None => {}
        }
        release_keys(ui.ctx(), held);
        self.show_confirm(ui);
        self.show_settings(ui);
        self.show_schema_compare(ui.ctx());
        self.show_plan_prompt(ui.ctx());
        self.show_param_prompt(ui.ctx());
        self.show_run_on_picker(ui.ctx());
        self.show_binds_prompt(ui.ctx());
        self.show_profile_form(ui.ctx());
        self.show_delete_question(ui.ctx());
        self.show_password_prompt(ui.ctx());
        self.show_transfer_dialogs(ui.ctx());
        self.show_secret_dialogs(ui.ctx());
    }

    /// Writes what the index tabs owe the store and ends every open connection's DB thread, so a
    /// window that closes leaves neither a change behind nor a thread behind.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_tabs();
        self.save_open_profiles();
        self.write_index_views();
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
mod events;
mod everywhere;
mod export;
mod filter;
mod follow;
mod health;
mod index_details;
mod kill;
mod messages;
mod panels;
mod params;
mod passwords;
mod paused;
mod plan_ai;
mod plan_compare;
mod plan_file;
mod refresh;
mod run;
mod run_on;
mod schema_compare;
mod script_pieces;
mod search;
mod sort;
mod transfer;
mod view;
mod views;

#[cfg(test)]
mod tests;
