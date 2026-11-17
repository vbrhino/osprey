use super::*;
use crate::kv::protocol::{KeyCursor, KeyHeader, Ttl};
use crate::kv::reply::MAX_VALUE_BYTES;
use crate::ui::app::ai::NO_AI_FOR_REDIS;
use crate::ui::app::run::NO_PLAN_FOR_REDIS;
use crate::ui::app::view::LOAD_MORE;
use crate::ui::key_header::NOT_SHOWN;

/// What the quick search box hints, drawn only while the search is open.
const PALETTE_HINT: &str = "table, view, procedure… · Alt+Enter shows it in the tree";

/// The Redis profile a test connects: `database` is its index, `read_only` as given.
pub(super) fn redis_profile(id: i64, read_only: bool, database: &str) -> Profile {
    Profile {
        id: Some(id),
        folder: String::new(),
        name: "cache".to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        cfg: ConnConfig {
            host: "example.test".to_owned(),
            port: 6379,
            database: Some(database.to_owned()),
            user: String::new(),
            password: String::new(),
            trust_cert: false,
            encrypt: false,
            read_only,
            auth: Auth::Password,

            ..ConnConfig::default()
        },
        kind: Kind::Redis,
        color: None,
    }
}

/// The database a Redis connection names itself by: the server as the URL names it, the index as
/// the database.
fn redis_key(database: &str) -> DbKey {
    DbKey {
        server_name: "redis://example.test:6379".to_owned(),
        database: database.to_owned(),
    }
}

/// Opens a Redis connection for `profile` on a fake Redis thread of its own and lets it report its
/// server and its database; returns that thread's ends, with the `Connect` already spent.
pub(super) fn open_redis(app: &mut App, workers: &KvWorkers, profile: Profile) -> KvEnds {
    let database = profile.cfg.database.clone().unwrap_or_default();
    save_profile(app, &profile);
    app.connect(profile);
    let (sent, events, cancel) = workers
        .last()
        .expect("the Redis thread of the new connection");
    sent.try_iter().for_each(drop);
    events
        .send(Event::Connected {
            server: "Redis 7.2".to_owned(),
        })
        .expect("the connected answer");
    events
        .send(Event::ContextChanged(redis_key(&database)))
        .expect("the context answer");
    app.drain_events();
    (sent, events, cancel)
}

/// The `Execute` the app sent to its Redis thread: its script and whether it may write.
fn sent_kv_execute(sent: &Receiver<KvCommand>) -> (String, bool) {
    sent.try_iter()
        .find_map(|command| match command {
            KvCommand::Execute {
                script,
                allow_write,
                ..
            } => Some((script, allow_write)),
            _ => None,
        })
        .expect("the app sent no Redis run")
}

/// Whether nothing that runs a script waits on the Redis thread; a scan is not a run.
fn no_kv_run_sent(sent: &Receiver<KvCommand>) -> bool {
    sent.try_iter()
        .all(|command| !matches!(command, KvCommand::Execute { .. }))
}

/// Whether the connections panel draws a line holding `needle`.
fn tree_says(app: &mut App, needle: &str) -> bool {
    texts(|ui| app.show_panels(ui))
        .iter()
        .any(|shown| shown.contains(needle))
}

/// What kind of Redis command this is, for a failure message: `KvCommand` prints no `Debug`,
/// because one would carry a password.
pub(super) fn command_kind(command: &KvCommand) -> &'static str {
    match command {
        KvCommand::Connect(_) => "Connect",
        KvCommand::Execute { .. } => "Execute",
        KvCommand::ReadKey { .. } => "ReadKey",
        KvCommand::FolderTable { .. } => "FolderTable",
        KvCommand::KeyConsumers { .. } => "KeyConsumers",
        KvCommand::Scan { .. } => "Scan",
        KvCommand::Analyse { .. } => "Analyse",
        KvCommand::Health => "Health",
        KvCommand::Disconnect => "Disconnect",
        KvCommand::Shutdown => "Shutdown",
    }
}

/// The `ReadKey` the app sent to its Redis thread: its key, its type and where the page starts.
fn sent_kv_read(sent: &Receiver<KvCommand>) -> (String, String, KeyCursor) {
    sent.try_iter()
        .find_map(|command| match command {
            KvCommand::ReadKey {
                key, kind, from, ..
            } => Some((key, kind, from)),
            _ => None,
        })
        .expect("the app sent no key read")
}

/// Ships one page of a key read the way the Redis thread does: `opens` is false for a page that
/// continues a set already on screen, which the thread does not open again. `rows` is what the grid
/// gets, `entries` what the page counted of the key.
fn ship_page(
    events: &Sender<Event>,
    query_id: u64,
    rows: usize,
    entries: u64,
    total: Option<u64>,
    next: Option<KeyCursor>,
) {
    ship_page_opening(events, query_id, rows, entries, total, next, true);
}

/// The page of a key read, with the set it belongs to opened only when `opens` says so.
fn ship_page_opening(
    events: &Sender<Event>,
    query_id: u64,
    rows: usize,
    entries: u64,
    total: Option<u64>,
    next: Option<KeyCursor>,
    opens: bool,
) {
    let set = chunk(1, rows, "v");
    if opens {
        events
            .send(Event::ResultStarted {
                query_id,
                set_index: 0,
                columns: set.columns().to_vec(),
            })
            .expect("the set opens");
    }
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: set,
        })
        .expect("the page arrives");
    events
        .send(Event::KeyPage {
            query_id,
            entries,
            total,
            next,
        })
        .expect("the paging arrives");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::ZERO,
            total_rows: rows as u64,
        })
        .expect("the read ends");
}

/// Ships the header of a key read the way the Redis thread does: ahead of the rows, with the read
/// that opened the key.
fn ship_header(
    events: &Sender<Event>,
    query_id: u64,
    length: Option<u64>,
    ttl: Ttl,
    memory: Option<u64>,
    encoding: Option<&str>,
) {
    events
        .send(Event::KeyHeader {
            query_id,
            header: KeyHeader {
                key: "big".to_owned(),
                kind: "hash".to_owned(),
                length,
                ttl,
                memory,
                encoding: encoding.map(str::to_owned),
                groups: Vec::new(),
                read_at: std::time::Instant::now(),
            },
        })
        .expect("the header arrives");
}

/// Clicks the button drawn as `wanted` in the results area.
fn click(app: &mut App, wanted: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
}

/// Opens the key tab of `key`, of the kind the scan reported for it, on the Redis connection of
/// `profile_id`; returns the id the read of that key runs under.
fn open_key(
    app: &mut App,
    profile_id: i64,
    sent: &Receiver<KvCommand>,
    events: &Sender<Event>,
    key: &str,
    kind: &str,
) -> u64 {
    answer_first_scan(app, sent, events, key, kind);
    app.apply_tree_action(TreeAction::Tree {
        profile_id,
        ask: TreeAsk::Keys(KeyTreeAction::Open(key.to_owned())),
    });
    link(app).session.query_id
}

/// Draws one frame so the key tree asks for its first scan, answers that scan with a single key
/// `name` of kind `kind`, and lets the app take the answer.
pub(super) fn answer_first_scan(
    app: &mut App,
    sent: &Receiver<KvCommand>,
    events: &Sender<Event>,
    name: &str,
    kind: &str,
) {
    frame(app, &egui::Context::default(), Vec::new());
    match sent
        .try_iter()
        .find(|command| matches!(command, KvCommand::Scan { .. }))
    {
        Some(KvCommand::Scan { request_id, .. }) => events
            .send(Event::KeysScanned {
                request_id,
                prefix: String::new(),
                keys: vec![Item {
                    name: name.to_owned(),
                    detail: kind.to_owned(),
                }],
                complete: true,
            })
            .expect("the scan answer"),
        other => panic!(
            "the key tree asks for a scan, not a {}",
            other.map_or("nothing", |command| command_kind(&command))
        ),
    }
    app.drain_events();
}

// A Redis profile runs on a Redis thread, not on a DB thread, and its settings reach that thread
// as a Redis config: a profile connected with the SQL worker would never connect at all.
#[test]
fn a_redis_profile_opens_on_a_redis_thread_with_its_settings() {
    let (mut app, workers) = app_on_kv_workers();
    let profile = redis_profile(7, true, "3");
    save_profile(&mut app, &profile);
    app.connect(profile);

    let (sent, _events, _cancel) = workers
        .last()
        .expect("a Redis thread for the Redis profile");
    match sent.try_recv().expect("the connect command") {
        KvCommand::Connect(cfg) => assert_eq!(
            (cfg.host.as_str(), cfg.port, cfg.db, cfg.read_only),
            ("example.test", 6379, 3, true),
            "the profile's Redis settings"
        ),
        other => panic!(
            "a Redis connection starts with Connect, not a {} command",
            command_kind(&other)
        ),
    }
}

// A Redis profile without authentication that still reads the keychain never connects where the
// keychain cannot be read, and one that sends its old ACL user is refused by a server without ACLs.
#[test]
fn a_redis_profile_without_auth_connects_without_a_user_or_the_keychain() {
    let (mut app, workers) = app_on_kv_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(3301);
    let mut profile = redis_profile(3301, true, "0");
    profile.cfg.auth = Auth::None;
    profile.cfg.user = "sa".to_owned();
    save_profile(&mut app, &profile);
    app.connect(profile);

    assert!(app.password_prompt.is_none(), "nothing is asked");
    assert!(app.profile_error.is_none(), "no keychain error is shown");
    let (sent, _events, _cancel) = workers.last().expect("the profile connects");
    match sent.try_recv().expect("the connect command") {
        KvCommand::Connect(cfg) => {
            assert_eq!(cfg.user, "", "no ACL user");
            assert_eq!(cfg.password, "", "no password");
        }
        other => panic!(
            "a Redis connection starts with Connect, not a {} command",
            command_kind(&other)
        ),
    }
}

// A database index the server cannot have is refused as the engine's connect failure, and said under
// the profile row the user clicked: silently leaving the profile closed would look like a server
// that is merely slow.
#[test]
fn a_bad_database_index_is_said_in_the_tree() {
    let (mut app, workers) = app_on_kv_workers();
    let profile = redis_profile(7, true, "99");
    save_profile(&mut app, &profile);
    app.connect(profile);

    assert!(
        app.link_index(7).is_none(),
        "no connection opened for a database the server cannot have"
    );
    let (sent, _events, _cancel) = workers.last().expect("the thread the refusal ended");
    assert!(
        sent.try_recv().is_err(),
        "no Connect reaches a thread for a database the server cannot have"
    );
    assert!(
        tree_says(&mut app, "database must be a number from 0 to 15"),
        "the tree says why the profile did not open"
    );
}

// A run in a tab bound to a Redis profile goes to that profile's Redis thread and is filed under
// the database that thread named: sending it to the SQL worker, or filing it under the SQL name of
// the same server, would run nothing and log nothing the user would find back.
#[test]
fn a_redis_run_goes_to_the_redis_thread_and_into_the_log() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.run("GET a".to_owned());

    let (script, allow_write) = sent_kv_execute(&sent);
    assert_eq!(script, "GET a");
    assert!(!allow_write, "a plain run never carries the override");
    let entries = store(&app)
        .history(&redis_key("0"), "", 10)
        .expect("the query log");
    assert!(
        entries.iter().any(|entry| entry.sql == "GET a"),
        "the Redis command is logged under the Redis database: {entries:?}"
    );
}

// A write refused by the Redis gate opens the override question on a read-only connection, and
// only an answered override sends the write with `allow_write`: sending it unasked would write
// over a connection the user set to read-only.
#[test]
fn a_redis_write_on_a_read_only_connection_asks_before_the_override() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    link_mut(&mut app).override_on = true;

    app.run("SET a 1".to_owned());

    assert!(no_kv_run_sent(&sent), "the question is asked first");
    let question = app.confirm.as_ref().expect("the override question");
    assert_eq!(question.dialog.kind(), ConfirmKind::Override);
    assert_eq!(
        question.dialog.sql(),
        "SET a 1",
        "the question names the script it was asked for"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));
    let (script, allow_write) = sent_kv_execute(&sent);
    assert_eq!(script, "SET a 1");
    assert!(allow_write, "the answered override lets this one run write");
}

// Confirm-before-write is a setting of the database and classifies with the Redis gate: a Redis
// write on a database that asks for confirmation needs asking, and a read on it does not.
#[test]
fn a_redis_write_on_a_confirming_database_asks() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, false, "0"));
    store(&app)
        .set_confirm_writes(7, "0", true)
        .expect("confirm writes on");
    app.load_confirm_writes(7, &redis_key("0"));

    app.run("DEL a".to_owned());

    assert!(no_kv_run_sent(&sent), "the write waits for an answer");
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the write question")
            .dialog
            .kind(),
        ConfirmKind::Write
    );
}

// The gate asks the engine's own classifier, not the SQL one: the SQL gate reads `GET a` as a
// statement that may not start a batch, so a Redis run classified by it would open a write dialog
// for a plain read and the command would never reach the server.
#[test]
fn a_redis_read_on_a_confirming_database_runs_without_asking() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, false, "0"));
    store(&app)
        .set_confirm_writes(7, "0", true)
        .expect("confirm writes on");
    app.load_confirm_writes(7, &redis_key("0"));

    app.run("GET a".to_owned());

    assert!(app.confirm.is_none(), "a Redis read asks nothing");
    let (script, allow_write) = sent_kv_execute(&sent);
    assert_eq!(script, "GET a");
    assert!(!allow_write, "a plain run never carries the override");
}

// The key tree of an open Redis profile lists what its scan returned, and a click on a key opens a
// tab running the command for the kind the server reported for that key: a key opened with the
// wrong command shows nothing.
#[test]
fn the_key_tree_lists_keys_and_a_click_opens_one_with_its_command() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    answer_first_scan(&mut app, &sent, &events, "config", "hash");

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        drawn.iter().any(|shown| shown == "config"),
        "the key hangs under its profile: {drawn:?}"
    );

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 7,
        ask: TreeAsk::Keys(KeyTreeAction::Open("config".to_owned())),
    });
    assert_eq!(
        app.tabs.active().key(),
        Some("config"),
        "the key got a tab of its own"
    );
    let (key, kind, from) = sent_kv_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str(), from),
        ("config", "hash", KeyCursor::Start),
        "a hash key is read in pages, not whole"
    );
}

// A key tab says how much of the key is on screen and offers the next page only while there is
// one: a grid that quietly stops at its first thousand rows reads as the whole value, and an offer
// that outlives the last page is a button that does nothing.
#[test]
fn a_key_tab_offers_the_next_page_until_the_cursor_runs_out() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "big", "hash");
    let (key, kind, from) = sent_kv_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str(), from),
        ("big", "hash", KeyCursor::Start),
        "the tab opens on the first page"
    );
    ship_page(
        &events,
        query_id,
        3,
        1_000,
        Some(2_500),
        Some(KeyCursor::Scan(42)),
    );
    app.drain_events();

    assert!(
        status_says(&mut app, "1000 of 2500"),
        "the status line says how far the key is read"
    );
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn.iter().any(|text| text == LOAD_MORE),
        "the grid offers the rest of the key: {drawn:?}"
    );

    click(&mut app, LOAD_MORE);
    let (key, kind, from) = sent_kv_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str(), from),
        ("big", "hash", KeyCursor::Scan(42)),
        "the next page continues from the cursor the first left"
    );
    ship_page_opening(
        &events,
        link(&app).session.query_id,
        2,
        1_500,
        Some(2_500),
        None,
        false,
    );
    app.drain_events();

    assert_eq!(
        app.tabs.active().sets.len(),
        1,
        "a page lands in the set that is already on screen"
    );
    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        5,
        "the next page appends to the rows of the first"
    );
    assert!(status_says(&mut app, "2500 of 2500"), "the pages add up");
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        !drawn.iter().any(|text| text == LOAD_MORE),
        "the cursor came back 0, there is nothing left to offer: {drawn:?}"
    );
}

// A value cut to its first megabyte has to say so: shown without a word about the rest, a 3 MiB
// blob reads as the whole of what the key holds.
#[test]
fn a_string_longer_than_a_mebyte_says_what_is_not_shown() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "blob", "string");
    ship_page(&events, query_id, 1, 1 << 20, Some(3 * 1024 * 1024), None);
    app.drain_events();

    assert!(
        status_says(&mut app, "first 1 MiB of 3145728"),
        "the status line names the size of the value"
    );
}

// A value that fits whole is not announced as cut: a `>` that should be a `>=` labels a 1 MiB string
// "first 1 MiB of 1048576" and the user looks for a rest that is already on screen.
#[test]
fn a_string_of_exactly_a_mebyte_is_not_announced_as_cut() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "blob", "string");
    ship_page(
        &events,
        query_id,
        1,
        MAX_VALUE_BYTES,
        Some(MAX_VALUE_BYTES),
        None,
    );
    app.drain_events();

    assert!(
        status_says(&mut app, "1 rows in"),
        "the whole value is on screen, so the status line says nothing about a cut: {:?}",
        texts(|ui| app.show_status(ui))
    );
}

// A key the server would not count has no total to divide by: a status line of "3 of " or a paging
// state that drops the rows is what a `total: None` reply must never produce.
#[test]
fn a_key_page_without_a_total_says_nothing_about_it() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "mystery", "");
    let no_total: Option<u64> = None;
    ship_page(&events, query_id, 3, 3, no_total, None);
    app.drain_events();

    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        3,
        "the rows arrive anyway"
    );
    assert!(
        status_says(&mut app, "3 rows in"),
        "no total means the ordinary status line: {:?}",
        texts(|ui| app.show_status(ui))
    );
}

// A page that fails leaves the pages already on screen where they are: a grid wiped by a transient
// error throws away what the user was reading, and a cursor lost with it starts the key over.
#[test]
fn a_page_that_fails_leaves_its_rows_and_its_cursor_on_screen() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "big", "hash");
    let (_key, _kind, from) = sent_kv_read(&sent);
    assert_eq!(from, KeyCursor::Start, "the tab opens on the first page");
    ship_page(
        &events,
        query_id,
        3,
        1_000,
        Some(2_500),
        Some(KeyCursor::Scan(42)),
    );
    app.drain_events();

    click(&mut app, LOAD_MORE);
    let (_key, _kind, from) = sent_kv_read(&sent);
    assert_eq!(
        from,
        KeyCursor::Scan(42),
        "the page was asked for by cursor"
    );
    events
        .send(Event::QueryFailed {
            query_id: link(&app).session.query_id,
            message: "connection lost".to_owned(),
        })
        .expect("the page fails");
    app.drain_events();

    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        3,
        "the page already on screen stays"
    );
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn.iter().any(|text| text == LOAD_MORE),
        "the cursor outlives the failed page: {drawn:?}"
    );
}

// A key the tree has no type for is still opened: the tab asks for a page of kind "" and the worker
// answers with `TYPE`, so an unknown key says what it is instead of showing an empty grid.
#[test]
fn a_key_of_an_unknown_kind_is_read_as_its_type() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    open_key(&mut app, 7, &sent, &events, "mystery", "");

    let (key, kind, from) = sent_kv_read(&sent);
    assert_eq!(
        (key.as_str(), kind.as_str(), from),
        ("mystery", "", KeyCursor::Start),
        "an unknown kind is sent as it is, not guessed into a read"
    );
}

// The row above the value is the first thing a user reads about a key, so every figure the server
// gave has to be in it, and a figure the login may not read has to say so on its own pill instead
// of taking the answered ones with it.
#[test]
fn the_key_header_shows_every_figure_and_n_a_for_the_one_that_was_refused() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "big", "hash");
    ship_header(
        &events,
        query_id,
        Some(2),
        Ttl::Never,
        None,
        Some("listpack"),
    );
    ship_page(&events, query_id, 2, 2, Some(2), None);
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    for wanted in ["big", "hash", "2 fields", "no TTL", NOT_SHOWN, "listpack"] {
        assert!(
            drawn.iter().any(|text| text == wanted),
            "{wanted} is not in the header row: {drawn:?}"
        );
    }
}

// A countdown that is still running is the one figure the row redraws by itself: an app that kept
// it fresh by asking the server again would send a pipeline per frame, and one that drew the read
// value as it stands would freeze the pill at the moment the key was opened.
#[test]
fn a_running_countdown_is_drawn_from_the_one_read_and_never_asks_again() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "big", "hash");
    assert_eq!(
        sent.try_iter()
            .filter(|command| matches!(command, KvCommand::ReadKey { .. }))
            .count(),
        1,
        "opening the key asks for one read"
    );
    ship_header(
        &events,
        query_id,
        Some(2),
        Ttl::Left(300_000),
        Some(64),
        Some("listpack"),
    );
    ship_page(&events, query_id, 2, 2, Some(2), None);
    app.drain_events();

    let ctx = egui::Context::default();
    for _ in 0..3 {
        frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    }
    assert!(
        sent.try_iter()
            .all(|command| !matches!(command, KvCommand::ReadKey { .. })),
        "a frame asked the server about the key again"
    );
    let drawn = texts(|ui| app.show_results(ui));
    for wanted in ["expires in 5m 00s", "64 B", "listpack"] {
        assert!(
            drawn.iter().any(|text| text == wanted),
            "{wanted} is not in the header row after the frames: {drawn:?}"
        );
    }
}

// Refreshing a key reads it again: a row that kept the figures of the read before shows a TTL that
// has run down since, and a size the key no longer has.
#[test]
fn refreshing_a_key_reads_its_header_again_and_replaces_the_row() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let query_id = open_key(&mut app, 7, &sent, &events, "big", "hash");
    ship_header(
        &events,
        query_id,
        Some(2),
        Ttl::Never,
        Some(64),
        Some("listpack"),
    );
    ship_page(&events, query_id, 2, 2, Some(2), None);
    app.drain_events();
    assert!(
        texts(|ui| app.show_results(ui))
            .iter()
            .any(|text| text == "64 B"),
        "the first read has its row"
    );

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 7,
        ask: TreeAsk::Keys(KeyTreeAction::Open("big".to_owned())),
    });
    assert_eq!(
        app.tabs.active().key_tab().unwrap().header,
        None,
        "the read that starts over drops the row of the one before"
    );
    let (key, _, from) = sent_kv_read(&sent);
    assert_eq!(
        (key.as_str(), from),
        ("big", KeyCursor::Start),
        "refreshing the key reads it from its first page again"
    );

    ship_header(
        &events,
        link(&app).session.query_id,
        Some(9),
        Ttl::Never,
        Some(128),
        Some("hashtable"),
    );
    ship_page(&events, link(&app).session.query_id, 2, 2, Some(9), None);
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    for wanted in ["9 fields", "128 B", "hashtable"] {
        assert!(
            drawn.iter().any(|text| text == wanted),
            "{wanted} is not in the refreshed row: {drawn:?}"
        );
    }
    for gone in ["2 fields", "64 B", "listpack"] {
        assert!(
            !drawn.iter().any(|text| text == gone),
            "the refreshed row still shows {gone}: {drawn:?}"
        );
    }
}

// A header is filed in the tab that ran the read it came from: one that arrives for a read the tab
// has replaced would put the old key's figures above the new key's value.
#[test]
fn a_header_of_a_read_the_tab_replaced_does_not_replace_the_row() {
    let (mut app, workers) = app_on_kv_workers();
    let (_sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    let stale = open_key(&mut app, 7, &_sent, &events, "big", "hash");
    ship_page(&events, stale, 2, 2, Some(2), None);
    app.drain_events();

    app.apply_tree_action(TreeAction::Tree {
        profile_id: 7,
        ask: TreeAsk::Keys(KeyTreeAction::Open("big".to_owned())),
    });
    ship_header(
        &events,
        stale,
        Some(2),
        Ttl::Never,
        Some(64),
        Some("listpack"),
    );
    app.drain_events();

    assert_eq!(
        app.tabs.active().key_tab().unwrap().header,
        None,
        "the header of the replaced read is not filed"
    );
    let drawn = texts(|ui| app.show_results(ui));
    for unwanted in ["2 fields", "64 B", "listpack"] {
        assert!(
            !drawn.iter().any(|text| text == unwanted),
            "the row of the replaced read is drawn: {unwanted} in {drawn:?}"
        );
    }
}

// A lost Redis connection reopens with `Connected` on the same link: a key tree that kept its scans
// lists the keys of the dropped session and never asks the reopened one.
#[test]
fn a_reopened_redis_connection_scans_its_key_tree_again() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    answer_first_scan(&mut app, &sent, &events, "stale", "string");

    events
        .send(Event::Connected {
            server: "Redis 7.2".to_owned(),
        })
        .expect("the reopen");
    events
        .send(Event::ContextChanged(redis_key("0")))
        .expect("the context of the reopen");
    app.drain_events();
    answer_first_scan(&mut app, &sent, &events, "fresh", "string");

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        drawn.iter().any(|shown| shown == "fresh") && !drawn.iter().any(|shown| shown == "stale"),
        "the tree lists the keys of the reopened connection only: {drawn:?}"
    );
}

// Explain, the AI panel and the quick search work on SQL objects: on a Redis tab they say they do
// not apply instead of asking a Redis server for a plan or offering table names.
#[test]
fn explain_the_ai_and_the_search_are_off_for_a_redis_tab() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.explain("GET a".to_owned(), false);
    assert!(
        no_kv_run_sent(&sent),
        "a Redis connection is sent no plan request"
    );
    assert!(
        status_says(&mut app, NO_PLAN_FOR_REDIS),
        "the status line says why nothing ran"
    );

    let drawn = texts(|ui| app.show_ai_panel(ui));
    assert!(
        drawn.iter().any(|shown| shown == NO_AI_FOR_REDIS),
        "the AI panel says it does not work here: {drawn:?}"
    );

    let ctx = egui::Context::default();
    let drawn = pressed_ctrl_p(&ctx, &mut app);
    assert!(
        !drawn.iter().any(|shown| shown == PALETTE_HINT),
        "Ctrl+P opens no object search over a Redis tab: {drawn:?}"
    );
}

// A plan request that reaches a Redis thread anyway must fail the tab with the engine named: a
// dropped command leaves the tab on Running for good.
#[test]
fn a_plan_sent_to_a_redis_connection_fails_the_tab() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.send_explain(7, "GET a".to_owned(), false);

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("Explain is not available on Redis".to_owned())
    );
    assert!(
        status_says(&mut app, "Explain is not available on Redis"),
        "the status line says why nothing ran"
    );
    assert!(no_kv_run_sent(&sent), "nothing reached the Redis thread");
}

// A Redis command that reaches a SQL Server connection must fail the tab with the engine named:
// a dropped command leaves the tab on Running for good.
#[test]
fn a_redis_command_sent_to_a_sql_connection_fails_the_tab() {
    let (mut app, workers) = app_on_workers(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    );
    let (sent, _events) = open_connection(
        &mut app,
        &workers,
        profile(Some(7), "", "example", Environment::Test, false),
    );

    connected_query(&mut app, "SELECT 1");
    sent.try_iter().for_each(drop);

    app.send_kv(
        7,
        KvCommand::Scan {
            request_id: 1,
            prefix: String::new(),
        },
    );

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("Redis commands is not available on SQL Server".to_owned())
    );
    assert!(sent.try_recv().is_err(), "nothing reached the SQL thread");
}

/// The text the quick search draws after Ctrl+P: the frame that carries the key, then the frame
/// that draws the window, because egui paints a fresh window one frame late.
fn pressed_ctrl_p(ctx: &egui::Context, app: &mut App) -> Vec<String> {
    let key = |pressed: bool| egui::Event::Key {
        key: egui::Key::P,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    frame_of(|ui| app.show_search(ui), ctx, vec![key(true), key(false)]);
    frame_of(|ui| app.show_search(ui), ctx, Vec::new())
}

// The same two frames over a SQL tab do draw the search box: without that half, the Redis half
// above would pass on an app that never draws anything.
#[test]
fn ctrl_p_still_opens_the_search_on_a_sql_tab() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let drawn = pressed_ctrl_p(&egui::Context::default(), &mut app);
    assert!(
        drawn.iter().any(|shown| shown == PALETTE_HINT),
        "the search opens over a SQL tab: {drawn:?}"
    );
}

// A tab of a Redis profile that was disconnected is still a Redis tab: caps read from the absent
// link would answer SQL Server and put an AI panel over a buffer of Redis commands.
#[test]
fn a_disconnected_redis_tab_still_says_the_ai_does_not_work_there() {
    let (mut app, workers) = app_on_kv_workers();
    open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    app.disconnect_link(7);

    let drawn = texts(|ui| app.show_ai_panel(ui));
    assert!(
        drawn.iter().any(|shown| shown == NO_AI_FOR_REDIS),
        "the AI panel still says it does not work here: {drawn:?}"
    );
}

// A Redis connection is closed on its own thread: routed through the SQL path the command is
// dropped, and the window would say "not connected" over a Redis server that is still open.
#[test]
fn disconnecting_a_redis_connection_sends_its_own_disconnect() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.disconnect_link(7);

    assert!(
        sent.try_iter()
            .any(|command| matches!(command, KvCommand::Disconnect)),
        "the Redis thread is asked to hang up"
    );
    assert!(app.link_index(7).is_none(), "the link is gone");
}

// Cancel reaches the flag of the Redis thread: a cancel that raised a DB handle's flag would leave
// the Redis command running while the window says it stopped.
#[test]
fn cancelling_a_redis_query_raises_the_redis_threads_flag() {
    let (mut app, workers) = app_on_kv_workers();
    let (_sent, _events, cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.run("GET a".to_owned());
    app.request_cancel();

    assert!(
        cancel.load(Ordering::Relaxed),
        "the Redis thread is asked to stop its query"
    );
}

// Why a profile could not open is said under its row, and stops being said once the fixed profile
// opens: a line that outlives its failure tells the user about a connection they no longer have.
#[test]
fn a_fixed_profile_stops_complaining_in_the_tree() {
    let (mut app, workers) = app_on_kv_workers();
    save_profile(&mut app, &redis_profile(7, true, "99"));
    app.connect(redis_profile(7, true, "99"));
    assert!(
        tree_says(&mut app, "database must be a number from 0 to 15"),
        "the bad index is said under the profile"
    );
    // The thread the refused connection was given; the fixed profile gets the next one.
    drop(workers.last());

    open_redis(&mut app, &workers, redis_profile(7, true, "1"));

    assert!(
        !tree_says(&mut app, "database must be a number from 0 to 15"),
        "the line is gone once that profile connects"
    );
}

// A Redis thread that dies on its connect (a panic, as `rediss://` did) leaves a link that never
// connects: the run it holds waits forever and Connect, seeing the link, does nothing.
#[test]
fn a_redis_thread_that_ends_while_connecting_fails_the_connect_and_frees_the_profile() {
    let (mut app, workers) = app_on_kv_workers();
    let profile = redis_profile(7, true, "0");
    save_profile(&mut app, &profile);
    let tab = app.tabs.add_for(Some(7));
    app.tabs.select(tab);
    app.run("GET shop:1".to_owned());
    assert!(app.pending.is_some(), "the run waits for its connection");
    drop(workers.last().expect("the Redis thread of the run"));

    app.drain_events();

    assert!(app.link_index(7).is_none(), "the link stops connecting");
    assert!(app.pending.is_none(), "the held run is dropped");
    assert!(
        tree_says(&mut app, THREAD_STOPPED),
        "the profile row says why"
    );
    app.connect(profile);
    assert!(workers.last().is_some(), "Connect opens a new Redis thread");
}

// The Analyse button has to reach the Redis thread of the tab on screen with the default sample; a
// tab left idle would show an analysis that never started.
#[test]
fn analyse_asks_the_redis_thread_for_the_default_sample() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.analyse();

    let sample = sent.try_iter().find_map(|command| match command {
        KvCommand::Analyse { sample, .. } => Some(sample),
        _ => None,
    });
    assert_eq!(sample, Some(crate::kv::memory::DEFAULT_SAMPLE));
    assert!(
        matches!(app.tabs.active().status, Status::Running { .. }),
        "the tab shows the analysis as running"
    );
}

// A second click while the analysis runs must not start another: two scans of one connection would
// answer under ids the tab has already moved past.
#[test]
fn analyse_on_a_busy_connection_sends_nothing() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    app.analyse();
    sent.try_iter().for_each(drop);

    app.analyse();

    assert!(
        sent.try_iter().next().is_none(),
        "a second analysis went out"
    );
}

// The Analyse button is drawn on Redis connections only, but the method is reachable from anywhere:
// on a SQL connection it must send nothing.
#[test]
fn analyse_on_a_sql_connection_sends_nothing() {
    let (mut app, workers) = app_on_workers(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    );
    let (sent, _events) = open_connection(
        &mut app,
        &workers,
        profile(Some(7), "", "example", Environment::Test, false),
    );
    sent.try_iter().for_each(drop);

    app.analyse();

    assert!(
        sent.try_iter().next().is_none(),
        "the SQL thread was sent a command"
    );
}

// a `?` or `:x` in a Redis command or an Elasticsearch URL is part of the command: a prompt there
// would stop every `_search?q=` request.
#[test]
fn a_redis_command_with_a_question_mark_runs_without_a_prompt() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, _events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));

    app.run_with_parameters("GET a?b".to_owned());

    assert!(app.param_prompt.is_none());
    assert!(!no_kv_run_sent(&sent), "the command ran");
}
