use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::ai::{AI_THREAD_STOPPED, LOCAL_ONLY, PROVIDER_GONE};
use super::connection::{PASSWORD_NOT_TOUCHED, THREAD_STOPPED};
use super::panels::{HISTORY_LIMIT, RECENT_LIMIT};
use super::view::{
    AI_TAB, ALL_SETTINGS, CANCEL, CANCELLING, CONNECTIONS_PANEL, CONNECTIONS_WIDTH, DATES, EDITOR,
    GRID, HIDE_CONNECTIONS, HIDE_SIDE, HISTORY_TAB, LINE_NUMBERS, NULL, NUMBERS, OVERRIDE,
    PLAN_TAB, PREFERENCES, READ_ONLY, RECENT, RECONNECT_AT_START, ROW_COUNTS, SETTINGS,
    SHOW_CONNECTIONS, SHOW_SIDE, SIDE_PANEL, SIDE_WIDTH, START, STICKY_PATH, TEXT_SIZE, TREE,
    WRAP_LINES, status_text,
};
use super::*;
use crate::ai::runner::{AiCommand, AiEvent, AiHandle};
use crate::ai::tasks::Task;
use crate::conn::config::{ConnConfig, DbKey};
use crate::db::catalog::{DbObject, Item, Node, ObjectKind};
use crate::db::protocol::Command;
use crate::es::protocol::EsCommand;
use crate::es::worker::EsHandle;
use crate::kv::protocol::KvCommand;
use crate::kv::worker::KvHandle;
use crate::model::result::{ColumnMeta, ResultSet};
use crate::pulsar::worker::PulsarHandle;
use crate::store::ai::AiProvider;
use crate::store::profiles::Profile;
use crate::store::profiles::{Auth, Environment, Kind};
use crate::ui::ai_panel::AiAction;
use crate::ui::conn_tree::TreeAction;
use crate::ui::explorer::ExplorerAction;
use crate::ui::explorer::name_of;
use crate::ui::history::HistoryAction;
use crate::ui::icons;
use crate::ui::index_tree::IndexTreeAction;
use crate::ui::key_tree::KeyTreeAction;
use crate::ui::link::{Backend, HealthPoll};
use crate::ui::profiles::{environment_color, profile_color};
use crate::ui::run_gate::ConfirmKind;
use crate::ui::session::{Session, Status};
use crate::ui::settings::SettingsAction;
use crate::ui::tree::Tree;
use crate::ui::tree::TreeAsk;

/// How wide a character is taken to be while sampling; the grid only has to agree with itself.
const CHAR_WIDTH: f32 = 8.0;

/// The connection a test app runs its tabs on: the stored profile it is opened from, id
/// [`STORED_PROFILE`].
const APP_PROFILE: i64 = 1;

/// The id of the stored profile a test app is connected from, and the one `connect_as` gives the
/// open connection.
const STORED_PROFILE: i64 = 1;

/// The server line every fake worker reports.
const SERVER: &str = "Microsoft SQL Server 2022";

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

/// What a fake worker answers with: the commands it was sent, and the channel to answer on.
type WorkerEnds = (Receiver<Command>, Sender<Event>);

/// What a fake Redis worker answers with: the commands it was sent, the channel to answer on, and
/// the flag its thread watches for a cancel.
type KvEnds = (Receiver<KvCommand>, Sender<Event>, Arc<AtomicBool>);

/// The fake workers an app spawns: it hands a new one to every connection the app opens, so a test
/// can watch two connections run side by side.
#[derive(Default)]
struct Workers(Arc<Mutex<VecDeque<WorkerEnds>>>);

impl Workers {
    /// The ends of the connection the app opened last; None when it opened none.
    fn last(&self) -> Option<WorkerEnds> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }
}

/// A spawner that queues the ends of every DB thread the app starts.
fn queued_spawner(workers: &Workers) -> Box<dyn FnMut() -> WorkerHandle> {
    let queue = Arc::clone(&workers.0);
    Box::new(move || {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((sent, events));
        WorkerHandle {
            commands,
            events: received,
            cancel: Arc::new(AtomicBool::new(false)),
            allowance: Arc::new(AtomicU64::new(u64::MAX)),
        }
    })
}

/// An app that spawns every connection it opens on a fake worker of its own, on `store` and the
/// reason it is not the file; it has no connection open yet. The profile a test app connects from
/// is saved first, because the tree only offers connections the store holds.
fn app_on_workers(store: Option<Store>, store_error: Option<String>) -> (App, Workers) {
    if let Some(store) = store.as_ref() {
        seed_stored_profile(store);
    }
    let workers = Workers::default();
    let app = App::with_worker(
        Spawners {
            worker: queued_spawner(&workers),
            kv: dead_kv_spawner(),
            es: dead_es_spawner(),
            pulsar: dead_pulsar_spawner(),
        },
        ai_without_a_thread(),
        store,
        store_error,
        fake_keychain(),
    );
    (app, workers)
}

/// The fake Redis workers an app spawns: it hands a new one to every Redis connection the app opens.
#[derive(Default)]
struct KvWorkers(Arc<Mutex<VecDeque<KvEnds>>>);

impl KvWorkers {
    /// The ends of the connection the app opened last; None when it opened none.
    fn last(&self) -> Option<KvEnds> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }
}

/// A spawner that queues the ends of every Redis thread the app starts.
fn queued_kv_spawner(workers: &KvWorkers) -> Box<dyn FnMut() -> KvHandle> {
    let queue = Arc::clone(&workers.0);
    Box::new(move || {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((sent, events, Arc::clone(&cancel)));
        KvHandle {
            commands,
            events: received,
            cancel,
        }
    })
}

/// A spawner whose Redis thread is not there: its commands go nowhere. SQL tests never ask for one.
fn dead_kv_spawner() -> Box<dyn FnMut() -> KvHandle> {
    Box::new(|| {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        drop((sent, events));
        KvHandle {
            commands,
            events: received,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    })
}

/// What a fake Elasticsearch thread answers with: the commands it was sent, the channel to answer
/// on, and the flag its thread watches for a cancel.
type EsEnds = (Receiver<EsCommand>, Sender<Event>, Arc<AtomicBool>);

/// The fake Elasticsearch threads an app spawns: one per Elasticsearch connection it opens.
#[derive(Default)]
struct EsWorkers(Arc<Mutex<VecDeque<EsEnds>>>);

impl EsWorkers {
    /// The ends of the connection the app opened last; None when it opened none.
    fn last(&self) -> Option<EsEnds> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }
}

/// An app on a store of its own whose Elasticsearch connections each get a fake Elasticsearch
/// thread of their own.
fn app_on_es_workers() -> (App, EsWorkers) {
    let store = Store::open_in_memory().expect("in memory store");
    seed_stored_profile(&store);
    let workers = EsWorkers::default();
    let queue = Arc::clone(&workers.0);
    let spawn_es: Box<dyn FnMut() -> EsHandle> = Box::new(move || {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((sent, events, Arc::clone(&cancel)));
        EsHandle {
            commands,
            events: received,
            cancel,
        }
    });
    let app = App::with_worker(
        Spawners {
            worker: dead_spawner(),
            kv: dead_kv_spawner(),
            es: spawn_es,
            pulsar: dead_pulsar_spawner(),
        },
        ai_without_a_thread(),
        Some(store),
        None,
        fake_keychain(),
    );
    (app, workers)
}

/// A spawner whose Elasticsearch thread is not there: its commands go nowhere.
fn dead_es_spawner() -> Box<dyn FnMut() -> EsHandle> {
    Box::new(|| {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        drop((sent, events));
        EsHandle {
            commands,
            events: received,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    })
}

/// A spawner whose Pulsar thread is not there: its commands go nowhere.
fn dead_pulsar_spawner() -> Box<dyn FnMut() -> PulsarHandle> {
    Box::new(|| {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        drop((sent, events));
        PulsarHandle {
            commands,
            events: received,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    })
}

/// An app that opens every Redis connection it makes on a fake Redis thread of its own, on a store
/// of its own.
fn app_on_kv_workers() -> (App, KvWorkers) {
    app_on_kv_worker_store(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    )
}

/// An app on `store` whose Redis connections each get a fake Redis thread of their own.
fn app_on_kv_worker_store(store: Option<Store>, store_error: Option<String>) -> (App, KvWorkers) {
    if let Some(store) = store.as_ref() {
        seed_stored_profile(store);
    }
    let workers = KvWorkers::default();
    let app = App::with_worker(
        Spawners {
            worker: dead_spawner(),
            kv: queued_kv_spawner(&workers),
            es: dead_es_spawner(),
            pulsar: dead_pulsar_spawner(),
        },
        ai_without_a_thread(),
        store,
        store_error,
        fake_keychain(),
    );
    (app, workers)
}

/// A spawner whose DB thread is not there: its commands go nowhere.
fn dead_spawner() -> Box<dyn FnMut() -> WorkerHandle> {
    Box::new(|| {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        drop((sent, events));
        WorkerHandle {
            commands,
            events: received,
            cancel: Arc::new(AtomicBool::new(false)),
            allowance: Arc::new(AtomicU64::new(u64::MAX)),
        }
    })
}

/// Saves the profile a test app connects from, so the tree offers it; a store that already holds
/// that id keeps the profile it saved there itself.
fn seed_stored_profile(store: &Store) {
    let held = store.profiles().is_ok_and(|profiles| {
        profiles
            .iter()
            .any(|profile| profile.id == Some(STORED_PROFILE))
    });
    if !held {
        store
            .save_profile(&stored_profile(Environment::Test, false))
            .expect("the profile of the test app");
    }
}

/// An app with one open connection on a fake worker: the stored profile of `STORED_PROFILE`, asked
/// for with `Command::Connect` and not yet answered. The `Connect` that opened it is already spent,
/// so what the test reads is what the app asks afterwards.
fn app_on_channels(
    store: Option<Store>,
    store_error: Option<String>,
) -> (App, Receiver<Command>, Sender<Event>) {
    let (mut app, workers) = app_on_workers(store, store_error);
    app.connect(stored_profile(Environment::Test, false));
    let (sent, events) = workers.last().expect("the worker of the open connection");
    sent.try_iter().for_each(drop);
    (app, sent, events)
}

/// Saves `profile` in the app's store and reads the list back, so the tree offers it.
fn save_profile(app: &mut App, profile: &Profile) {
    if let Some(store) = app.store.as_ref() {
        store.save_profile(profile).expect("the profile is saved");
    }
    app.reload_profiles();
}

/// Opens `profile` through the app on a fake worker of its own and lets that worker report its
/// server; returns the ends of that worker, with the `Connect` the app sent already spent.
fn open_connection(app: &mut App, workers: &Workers, profile: Profile) -> WorkerEnds {
    save_profile(app, &profile);
    app.connect(profile);
    let (sent, events) = workers.last().expect("the worker of the new connection");
    sent.try_iter().for_each(drop);
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    (sent, events)
}

/// Opens a second connection for `profile` through the app, on a fake worker of its own, and lets
/// that worker report it is on `example.test` in `database`; returns the ends of that worker.
fn connect(app: &mut App, workers: &Workers, profile: Profile, database: &str) -> WorkerEnds {
    save_profile(app, &profile);
    app.connect(profile);
    let (sent, events) = workers.last().expect("the worker of the new connection");
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    if !database.is_empty() {
        events
            .send(Event::ContextChanged(test_key(database)))
            .unwrap();
    }
    app.drain_events();
    (sent, events)
}

/// A link for `profile` on `handle`: nothing has been asked of that thread yet.
fn new_link(handle: WorkerHandle, profile: Profile) -> Link {
    Link {
        profile,
        backend: Backend::Sql(handle),
        session: Session::default(),
        tree: Tree::new(Kind::Mssql),
        favorites: BTreeMap::new(),
        recents: BTreeMap::new(),
        schema_marks: BTreeMap::new(),
        confirm_writes: BTreeMap::new(),
        catalog: HashMap::new(),
        catalog_pending: None,
        topic_schemas: BTreeMap::new(),
        override_on: false,
        cancelling: false,
        health: None,
        health_poll: HealthPoll::default(),
        session_set: Default::default(),
    }
}

/// The connection the tab on screen runs its queries on: what a single-connection test works on.
fn link(app: &App) -> &Link {
    app.active_link()
        .expect("the connection of the tab on screen")
}

/// The connection the tab on screen runs its queries on, to change.
fn link_mut(app: &mut App) -> &mut Link {
    app.active_link_mut()
        .expect("the connection of the tab on screen")
}

/// An AI thread that is not there: its commands go nowhere and it answers nothing, which is what
/// a test that never asks the AI needs.
fn ai_without_a_thread() -> AiHandle {
    let (commands, sent) = mpsc::channel();
    let (answered, events) = mpsc::channel();
    drop((sent, answered));
    AiHandle { commands, events }
}

/// Gives `app` an AI thread whose channels the test holds: `sent` collects the commands it sends,
/// `events` answers it.
fn hold_ai(app: &mut App) -> (Receiver<AiCommand>, Sender<AiEvent>) {
    let (commands, sent) = mpsc::channel();
    let (events, received) = mpsc::channel();
    app.ai = AiHandle {
        commands,
        events: received,
    };
    (sent, events)
}

/// An app on a store of its own.
fn app_on_test_channels() -> (App, Receiver<Command>, Sender<Event>) {
    app_on_channels(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    )
}

/// An app on a store of its own, opening every connection it makes on a fake worker of its own.
fn app_on_test_workers() -> (App, Workers) {
    app_on_workers(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    )
}

/// The store the test app writes to.
fn store(app: &App) -> &Store {
    app.store.as_ref().expect("the test store")
}

/// A table of the catalog, with the column completion would offer.
fn table(schema: &str, name: &str) -> CatalogObject {
    CatalogObject {
        schema: schema.to_owned(),
        name: name.to_owned(),
        kind: ObjectKind::Table,
        columns: vec![Item {
            name: "id".to_owned(),
            detail: "int".to_owned(),
        }],
    }
}

/// Hands the app the objects the DB thread read for `database`.
fn seed(app: &mut App, events: &Sender<Event>, database: &str, objects: Vec<CatalogObject>) {
    events
        .send(Event::Catalog {
            database: database.to_owned(),
            objects,
        })
        .unwrap();
    app.drain_events();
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
            auth: Auth::Password,

            ..ConnConfig::default()
        },
        kind: Kind::Mssql,
        color: None,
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
    link_mut(app).session.server = Some(SERVER.to_owned());
    app.run(sql.to_owned());
    link(app).session.query_id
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

/// A press of the primary button at `pos`, with the move that puts the pointer on the widget.
fn click_in(pos: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            pressed: true,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos,
            pressed: false,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        },
    ]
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

/// Where `pane` draws `wanted` in `ctx`, in the same context as the frames around it. The object
/// tree draws a kind glyph in front of the names of its rows, and a test names a row by its name.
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
            egui::Shape::Text(text)
                if text.galley.text() == wanted || name_of(text.galley.text()) == wanted =>
            {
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

/// Puts the test app's connection on `server` with its queries running in `database`.
fn connect_to(app: &mut App, server: &str, database: &str) {
    link_mut(app).session.server = Some(SERVER.to_owned());
    link_mut(app).session.context = Some(DbKey {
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

/// Whether the connections tree shows `text`.
fn shows(app: &mut App, text: &str) -> bool {
    texts(|ui| app.show_panels(ui))
        .iter()
        .any(|shown| shown == text)
}

/// Whether the status line says something starting with `text`.
fn status_says(app: &mut App, text: &str) -> bool {
    texts(|ui| app.show_status(ui))
        .iter()
        .any(|shown| shown.starts_with(text))
}

/// A store whose starred tables cannot be read: the panel has nothing to show for them.
fn store_that_reads_no_favorites(store: &Store) {
    store
        .conn()
        .execute("DROP TABLE favorite_tables", [])
        .expect("favorite_tables gone");
}

/// A `schema_marks` that reads nothing: the panel has nothing to show for the marks.
fn store_that_reads_no_marks(store: &Store) {
    store
        .conn()
        .execute("DROP TABLE schema_marks", [])
        .expect("schema_marks gone");
}

/// A `schema_marks` that takes no write: the mark of every schema is refused, its rows kept.
fn store_that_takes_no_marks(store: &Store) {
    for (name, when) in [("refused", "INSERT"), ("unmark_refused", "DELETE")] {
        store
            .conn()
            .execute(
                &format!(
                    "CREATE TRIGGER schema_marks_{name} BEFORE {when} ON schema_marks \
                     BEGIN SELECT RAISE(ABORT, 'the store is read only'); END"
                ),
                [],
            )
            .expect("a trigger refusing every write");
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
            "CREATE TABLE db_settings (profile_id INTEGER NOT NULL, \"database\" TEXT NOT NULL, \
                 confirm_writes INTEGER NOT NULL CHECK (confirm_writes = 42))",
            [],
        )
        .expect("db_settings back, refusing every insert");
}

/// Gives the test app's connection a stored profile of `environment` whose `read_only` is as given,
/// with its queries running in `database`.
fn connect_as(app: &mut App, environment: Environment, read_only: bool, database: &str) {
    link_mut(app).profile = stored_profile(environment, read_only);
    connect_to(app, "example.test", database);
}

/// A stored profile as the app holds an open connection from it: id `STORED_PROFILE`, no
/// password, named so it never stands for a profile a test saves itself.
fn stored_profile(environment: Environment, read_only: bool) -> Profile {
    profile(Some(STORED_PROFILE), "", "seed", environment, read_only)
}

/// Ends the query the session is running, the way the DB thread does, and lets the app take it.
fn finish_query(app: &mut App, events: &Sender<Event>) {
    events
        .send(Event::QueryDone {
            query_id: link(app).session.query_id,
            elapsed: Duration::from_millis(1),
            total_rows: 0,
        })
        .unwrap();
    app.drain_events();
}

/// The `Execute` the app sent: its script and whether it was allowed to write. A context change
/// asks for the catalog of the database it moved to, which is not a run and is stepped over.
fn sent_execute(sent: &Receiver<Command>) -> (String, bool) {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Execute {
                sql, allow_write, ..
            } => Some((sql, allow_write)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the app sent no run"))
}

/// Whether nothing that runs a script is waiting on the channel; the tree's catalog asks are not
/// runs, and a retired question may leave one of those behind.
fn no_run_sent(sent: &Receiver<Command>) -> bool {
    sent.try_iter()
        .all(|command| !matches!(command, Command::Execute { .. } | Command::Explain { .. }))
}

/// Whether `sent` holds the command that asks this worker to close its connection.
fn disconnect_sent(sent: &Receiver<Command>) -> bool {
    sent.try_iter()
        .any(|command| matches!(command, Command::Disconnect))
}

/// The `Explore` the app sent, or a failure naming what it sent instead.
fn sent_explore(sent: &Receiver<Command>) -> (u64, Node) {
    match sent.try_recv() {
        Ok(Command::Explore { request_id, node }) => (request_id, node),
        Ok(_) => panic!("the tree sends Command::Explore"),
        Err(_) => panic!("the tree sent nothing"),
    }
}

/// Answers the contents the tree just asked for with one object per (schema, name, kind).
fn answer_contents(
    app: &mut App,
    sent: &Receiver<Command>,
    events: &Sender<Event>,
    objects: &[(&str, &str, ObjectKind)],
) {
    let (request_id, node) = sent_explore(sent);
    let Node::Contents { database } = node else {
        panic!("the tree asks a database for its contents");
    };
    events
        .send(Event::Contents {
            request_id,
            database,
            objects: objects
                .iter()
                .map(|(schema, name, kind)| DbObject {
                    schema: (*schema).to_owned(),
                    name: (*name).to_owned(),
                    kind: *kind,
                    rows: None,
                })
                .collect(),
        })
        .unwrap();
    app.drain_events();
}

/// Whether `drawn` names `text`: the object tree draws a kind glyph in front of the names of its
/// rows, and a test names a row by its name.
fn names(drawn: &[String], text: &str) -> bool {
    drawn
        .iter()
        .any(|shown| shown == text || name_of(shown) == text)
}

/// The rectangles `pane` paints: their fill, their stroke and where they are.
fn rects(pane: impl FnMut(&mut egui::Ui)) -> Vec<egui::epaint::RectShape> {
    shapes(pane)
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        })
        .collect()
}

mod accessibility;
mod aggregate;
mod ai;
mod catalog;
mod connection;
mod console_strip;
mod ctrl_a;
mod cursors;
mod details;
mod diag;
mod env;
mod es;
mod export;
mod filter;
mod folder_tabs;
mod follow;
mod frame_alloc;
mod gate;
mod health;
mod housekeeping;
mod index_tabs;
mod index_views;
mod key_bodies;
mod kill;
mod layout;
mod messages;
mod panels;
mod params;
mod passwords;
mod paused;
mod plan;
mod preferences;
mod profile_tls;
mod pulsar;
mod readonly_default;
mod recents;
mod reconnect;
mod redis;
mod refresh;
mod run;
mod run_on;
mod schema_compare;
mod slow;
mod sort;
mod speed_search;
mod table_tabs;
mod tabs;
mod test_connection;
mod transfer;
mod tree;
mod value_pane;
