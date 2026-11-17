//! Load and memory suite: what the whole app costs with many links and tabs open, what it gives
//! back when they close, and what a big store costs to start on.
//!
//! `cargo run --release --example perf_load` runs the default scenarios in well under a minute.
//! `grid_forms_1m`, `grid_forms_1m_warm` (minutes of scrolling) and `threads_real_links` (the local
//! scratch servers) run only when `PERF_ONLY=<name>` names them. `PERF_RUNS` sets the frames of the
//! frame scenarios and
//! `PERF_LINKS` / `PERF_TABS` / `PERF_PROFILES` the load; every one of those a positive number, or
//! the run says so instead of measuring nothing. Each scenario prints one JSON line to
//! stdout, in the shape `perf_frames` prints, and a row to stderr; it reports and never gates.
//! The memory scenario runs first: it measures this process's own RSS, so a scenario before it
//! would be counted as part of what the load costs.
//!
//! Memory is this process's resident set as `ps -o rss=` reports it, in KiB, read in-process.
//! Threads are its kernel threads as `ps -M` lists them. The link scenarios either answer on fake
//! worker threads (no network) or connect to the local scratch servers on loopback
//! (127.0.0.1:14330 SQL, :16379 Redis, :19200 ES, :18080 Pulsar); nothing else is contacted.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use egui::ViewportId;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use osprey::ai::runner::AiHandle;
use osprey::conn::config::ConnConfig;
use osprey::db::protocol::{Command as DbCommand, Event};
use osprey::db::worker::{self as sql_worker, WorkerHandle};
use osprey::es::worker::{self as es_worker, EsHandle};
use osprey::kv::worker::{self as kv_worker, KvHandle};
use osprey::model::format::{CellFormat, NumberFormat};
use osprey::model::result::{ColumnMeta, ResultSet};
use osprey::pulsar::worker::{self as pulsar_worker, PulsarHandle};
use osprey::store::db::Store;
use osprey::store::profiles::{Auth, Environment, Kind, Profile};
use osprey::store::secrets::SecretError;
use osprey::store::tabs::SavedTab;
use osprey::ui::app::{App, Keychain};
use osprey::ui::grid::{Forms, GridView, column_widths, show_grid};
use osprey::ui::theme;

/// Size of the window the app is drawn in.
const WINDOW: [f32; 2] = [1280.0, 720.0];
/// Open connections of a loaded app.
const LINKS: usize = 20;
/// Editor tabs of a loaded app.
const TABS: usize = 50;
/// Frames of an idle app scenario.
const FRAMES: usize = 300;
/// The p95 budget of an app frame, in milliseconds.
const APP_BUDGET_MS: f64 = 16.0;
/// The p95 budget of an idle frame with the saved profiles in the tree, in milliseconds: a frame
/// that changes nothing lays out the rows it shows, not the whole listing.
const IDLE_TREE_BUDGET_MS: f64 = 1.0;
/// The p95 budget of an idle frame whose tab bar holds its tabs over the saved profiles, in
/// milliseconds: a frame that changes nothing looks up one profile per tab, not one per pair.
const IDLE_BAR_BUDGET_MS: f64 = 1.0;
/// The label the tab bar names its tabs by, and the tab it closes.
const TAB_TITLE: &str = "Query";
const CLOSE_TAB: &str = "Close tab";
/// The local scratch servers, loopback only.
const SQL_HOST: &str = "127.0.0.1";
const SQL_PORT: u16 = 14_330;
const REDIS_PORT: u16 = 16_379;
const ES_PORT: u16 = 19_200;
const PULSAR_PORT: u16 = 18_080;
/// Profiles and history rows of the startup store.
const STORE_PROFILES: usize = 1_000;
const STORE_HISTORY: usize = 100_000;
/// Rows and columns of the grid scrolled with a non-default number format.
const GRID_ROWS: usize = 1_000_000;
const GRID_COLUMNS: usize = 8;
/// Points the grid scrolls per frame: one screenful, so every row is drawn once.
const PAGE_POINTS: f32 = 600.0;
/// Frames the grid scenario scrolls, enough for [`GRID_ROWS`] at [`PAGE_POINTS`] per frame.
const GRID_FRAMES: usize = 40_000;
/// Rows the column widths are sampled from, and the metrics of that sample.
const SAMPLE_ROWS: usize = 100;
const CHAR_WIDTH: f32 = 7.0;
const MIN_WIDTH: f32 = 32.0;
const MAX_WIDTH: f32 = 400.0;
/// Frames of a 10 s idle window at 60 Hz of egui time.
const IDLE_SECONDS: usize = 10;
const STEP_DT: f32 = 1.0 / 60.0;

/// One scenario: its name, the frames a run gives it when `PERF_RUNS` says nothing, whether a run
/// without `PERF_ONLY` executes it, and its runner.
#[derive(Clone, Copy)]
struct Scenario {
    name: &'static str,
    /// Frames of a frame scenario; a scenario that measures one whole run ignores it.
    frames: usize,
    /// false for what a quick run must not pay for: minutes of frames, or servers it cannot assume.
    in_default_run: bool,
    /// The scenario over `frames` frames, as its JSON line.
    run: fn(usize) -> Result<serde_json::Value, Box<dyn Error>>,
}

/// Every scenario, in run order. `rss_open_close` comes first: its baseline is this process's own
/// RSS, so a scenario before it would be counted as part of what the load costs.
const SCENARIOS: [Scenario; 9] = [
    Scenario {
        name: "rss_open_close",
        frames: 0,
        in_default_run: true,
        run: |_: usize| rss_open_close(),
    },
    Scenario {
        name: "idle_20_links_50_tabs",
        frames: FRAMES,
        in_default_run: true,
        run: idle_with_load,
    },
    Scenario {
        name: "tab_switch_50_tabs",
        frames: FRAMES,
        in_default_run: true,
        run: tab_switch,
    },
    Scenario {
        name: "idle_1k_profiles_50_tabs",
        frames: FRAMES,
        in_default_run: true,
        run: idle_tab_bar,
    },
    Scenario {
        name: "threads_real_links",
        frames: 0,
        in_default_run: false,
        run: |_: usize| threads_real_links(),
    },
    Scenario {
        name: "grid_forms_1m",
        frames: GRID_FRAMES,
        in_default_run: false,
        run: |frames| grid_forms(frames, false),
    },
    Scenario {
        name: "grid_forms_1m_warm",
        frames: GRID_FRAMES,
        in_default_run: false,
        run: |frames| grid_forms(frames, true),
    },
    Scenario {
        name: "startup_1k_100k",
        frames: 0,
        in_default_run: true,
        run: |_: usize| startup(),
    },
    Scenario {
        name: "idle_repaints",
        frames: 0,
        in_default_run: true,
        run: |_: usize| idle_repaints(),
    },
];

impl Scenario {
    /// Whether this scenario runs when `PERF_ONLY` names `only`, or names nothing and it is part of
    /// the default run.
    fn wanted(&self, only: Option<&str>) -> bool {
        match only {
            Some(name) => self.name == name,
            None => self.in_default_run,
        }
    }
}

/// Fails when `PERF_ONLY` names no scenario.
fn check_only(only: Option<&str>) -> Result<(), String> {
    match only {
        Some(name) if !SCENARIOS.iter().any(|scenario| scenario.name == name) => {
            Err(format!("PERF_ONLY: unknown scenario `{name}`"))
        }
        _ => Ok(()),
    }
}

/// Runs the selected scenarios, printing a JSON line per scenario to stdout and a row to stderr.
fn main() -> Result<(), Box<dyn Error>> {
    let only = env::var("PERF_ONLY").ok();
    check_only(only.as_deref())?;
    let frames = positive("PERF_RUNS", env::var("PERF_RUNS").ok().as_deref())?;
    let mut out = match env::var("PERF_OUT") {
        Ok(path) => Some(
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?,
        ),
        Err(_) => None,
    };
    for scenario in SCENARIOS {
        if !scenario.wanted(only.as_deref()) {
            continue;
        }
        let value = (scenario.run)(frames.unwrap_or(scenario.frames))?;
        let line = value.to_string();
        println!("{line}");
        if let Some(file) = out.as_mut() {
            writeln!(file, "{line}")?;
        }
        eprintln!("{}: {}", scenario.name, summary(&value));
    }
    Ok(())
}

/// The positive number `name` asks for in `value`, or `None` when it is not set. Fails on garbage
/// or zero: those would run a scenario that measures nothing, or divide by zero on the load.
fn positive(name: &str, value: Option<&str>) -> Result<Option<usize>, String> {
    match value {
        None => Ok(None),
        Some(value) => match value.parse::<usize>() {
            Ok(number) if number > 0 => Ok(Some(number)),
            _ => Err(format!("{name}: `{value}` is not a positive number")),
        },
    }
}

/// The stderr row of one scenario: its numbers, in the order the JSON line has them.
fn summary(value: &serde_json::Value) -> String {
    value
        .as_object()
        .map(|fields| {
            fields
                .iter()
                .filter(|(key, _)| key.as_str() != "scenario")
                .map(|(key, value)| format!("{key}={value}"))
                .collect::<Vec<String>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// The JSON line of a frame scenario: the keys `perf_frames` prints, plus the load the app held and
/// the p95 budget its own acceptance names.
fn frame_line(
    name: &str,
    links: usize,
    tabs: usize,
    budget_ms: f64,
    timings: Vec<Duration>,
) -> serde_json::Value {
    let n = timings.len();
    let (median, p95, max) = summarize(timings);
    serde_json::json!({
        "scenario": name,
        "links": links,
        "tabs": tabs,
        "n": n,
        "median_ms": round(median),
        "p95_ms": round(p95),
        "max_ms": round(max),
        "budget_ms": budget_ms,
        "over": p95 > budget_ms,
    })
}

/// Two decimals of `value`, the precision these scenarios report at.
fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Median, nearest-rank p95 and max of `timings`, in milliseconds.
fn summarize(mut timings: Vec<Duration>) -> (f64, f64, f64) {
    timings.sort();
    let ms = |at: usize| timings[at].as_secs_f64() * 1_000.0;
    let last = timings.len() - 1;
    let median = if timings.len() % 2 == 1 {
        ms(last / 2)
    } else {
        (ms(last / 2) + ms(last / 2 + 1)) / 2.0
    };
    let p95 = (timings.len() as f64 * 0.95).ceil() as usize;
    (median, ms(p95.clamp(1, timings.len()) - 1), ms(last))
}

/// Steps `harness` `frames` times; returns the time of each step.
fn time_frames<S>(harness: &mut Harness<'_, S>, frames: usize) -> Vec<Duration> {
    let mut timings = Vec::with_capacity(frames);
    for _ in 0..frames {
        let started = Instant::now();
        harness.step();
        timings.push(started.elapsed());
    }
    timings
}

/// Resident memory of this process in KiB, as `ps` reports it.
fn rss_kib() -> Result<u64, Box<dyn Error>> {
    let pid = std::process::id().to_string();
    let out = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()?;
    if !out.status.success() {
        return Err("`ps -o rss= -p <pid>` failed".into());
    }
    let rss = String::from_utf8_lossy(&out.stdout);
    Ok(rss.trim().parse::<u64>()?)
}

/// Kernel threads of this process, as `ps -M` lists them (its header line does not count).
fn thread_count() -> Result<usize, Box<dyn Error>> {
    let pid = std::process::id().to_string();
    let out = Command::new("ps").args(["-M", "-p", &pid]).output()?;
    if !out.status.success() {
        return Err("`ps -M -p <pid>` failed".into());
    }
    if env::var("PERF_DEBUG").is_ok() {
        eprintln!("ps -M:\n{}", String::from_utf8_lossy(&out.stdout));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .count()
        .saturating_sub(1))
}

/// The engine of link `index`: SQL, Redis, Elasticsearch and Pulsar in turn.
fn kind_of(index: usize) -> Kind {
    match index % 4 {
        0 => Kind::Mssql,
        1 => Kind::Redis,
        2 => Kind::Elastic,
        _ => Kind::Pulsar,
    }
}

/// The profile of link `index`, pointing at the local scratch server of its engine.
fn link_profile(index: usize) -> Profile {
    let kind = kind_of(index);
    let (port, user, auth) = match kind {
        Kind::Mssql => (SQL_PORT, "sa", Auth::Password),
        Kind::Redis => (REDIS_PORT, "", Auth::Password),
        Kind::Elastic => (ES_PORT, "elastic", Auth::Password),
        Kind::Pulsar => (PULSAR_PORT, "", Auth::None),
    };
    Profile {
        id: None,
        folder: String::new(),
        name: format!("Link {index:02}"),
        environment: Environment::Test,
        ai_local_only: false,
        cfg: ConnConfig {
            host: SQL_HOST.to_owned(),
            port,
            user: user.to_owned(),
            auth,
            trust_cert: true,
            read_only: true,
            ..ConnConfig::default()
        },
        kind,
        color: None,
    }
}

/// The keychain stand-in's read: the password the local scratch servers log in with.
fn test_password(_: i64) -> Result<Option<String>, SecretError> {
    Ok(env::var("MSSQL_TEST_PASSWORD")
        .ok()
        .or_else(|| env::var("ES_TEST_PASSWORD").ok()))
}

/// The keychain stand-in's write: nothing is stored.
fn drop_password(_: i64, _: &str) -> Result<(), SecretError> {
    Ok(())
}

/// The keychain stand-in's delete: nothing is stored.
fn forget_password(_: i64) -> Result<(), SecretError> {
    Ok(())
}

/// The keychain stand-in of these scenarios.
fn keychain() -> Keychain {
    Keychain {
        password: test_password,
        set_password: drop_password,
        delete_password: forget_password,
    }
}

/// The store of the frame scenarios: `profiles` mixed-engine saved connections, the last `links` of
/// them named `Link NN` and open, the rest named `Idle NN` and left closed, and `tabs` saved tabs
/// bound to the open ones in turn. The open ones are the last the connections panel lists, so a bar
/// that looks a connection up by walking the saved list walks the whole list for it.
fn load_store(links: usize, tabs: usize, profiles: usize) -> Result<Store, Box<dyn Error>> {
    let store = Store::open_in_memory()?;
    let closed = profiles - links;
    let mut ids = Vec::with_capacity(profiles);
    for index in 0..profiles {
        let mut profile = link_profile(index);
        profile.name = if index < closed {
            format!("Idle {index:04}")
        } else {
            format!("Link {:04}", index - closed)
        };
        ids.push(store.save_profile(&profile)?);
    }
    store.set_open_profiles(&ids[closed..])?;
    let saved: Vec<SavedTab> = (0..tabs)
        .map(|tab| SavedTab {
            title: format!("{TAB_TITLE} {tab}"),
            sql: format!("select {tab}"),
            profile_id: Some(ids[closed + tab % links]),
        })
        .collect();
    store.save_tabs(&saved)?;
    Ok(store)
}

/// One fake worker thread: what the app sent it and where it answers.
struct Fake {
    commands: Receiver<DbCommand>,
    events: Sender<Event>,
    connected: bool,
}

/// The fake threads the app has started, in the order it started them.
type Fakes = Rc<RefCell<Vec<Fake>>>;

/// The app on `store`, every connection it opens on a fake thread; nothing leaves the process.
fn fake_app(store: Store) -> Result<(Harness<'static, App>, Fakes), Box<dyn Error>> {
    let fakes = Fakes::default();
    let started = Rc::clone(&fakes);
    let spawn_worker = Box::new(move || {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        started.borrow_mut().push(Fake {
            commands: sent,
            events,
            connected: false,
        });
        WorkerHandle {
            commands,
            events: received,
            cancel: Arc::new(AtomicBool::new(false)),
            allowance: Arc::new(AtomicU64::new(u64::MAX)),
        }
    });
    let spawn_kv = Box::new(|| {
        let (commands, _) = mpsc::channel();
        let (_, events) = mpsc::channel();
        KvHandle {
            commands,
            events,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    });
    let spawn_es = Box::new(|| {
        let (commands, _) = mpsc::channel();
        let (_, events) = mpsc::channel();
        EsHandle {
            commands,
            events,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    });
    let spawn_pulsar = Box::new(|| {
        let (commands, _) = mpsc::channel();
        let (_, events) = mpsc::channel();
        PulsarHandle {
            commands,
            events,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    });
    let (commands, _) = mpsc::channel();
    let (_, events) = mpsc::channel();
    let harness = Harness::builder()
        .with_size(WINDOW)
        .with_step_dt(STEP_DT)
        .with_context_setup(theme::install)
        .build_eframe(move |_| {
            App::with_spawners(
                spawn_worker,
                spawn_kv,
                spawn_es,
                spawn_pulsar,
                AiHandle { commands, events },
                Some(store),
                keychain(),
            )
        });
    Ok((harness, fakes))
}

/// The app on `store`, every connection on a real thread of its engine, against the local servers.
fn real_app(store: Store) -> Harness<'static, App> {
    Harness::builder()
        .with_size(WINDOW)
        .with_step_dt(STEP_DT)
        .with_context_setup(theme::install)
        .build_eframe(move |cc| {
            let ctx = cc.egui_ctx.clone();
            let kv_ctx = cc.egui_ctx.clone();
            let es_ctx = cc.egui_ctx.clone();
            let pulsar_ctx = cc.egui_ctx.clone();
            App::with_spawners(
                Box::new(move || {
                    sql_worker::spawn({
                        let ctx = ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                Box::new(move || {
                    kv_worker::spawn({
                        let ctx = kv_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                Box::new(move || {
                    es_worker::spawn({
                        let ctx = es_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                Box::new(move || {
                    pulsar_worker::spawn({
                        let ctx = pulsar_ctx.clone();
                        move || ctx.request_repaint()
                    })
                }),
                AiHandle {
                    commands: mpsc::channel().0,
                    events: mpsc::channel().1,
                },
                Some(store),
                keychain(),
            )
        })
}

/// Answers `Connected` to every fake thread the app has asked to connect, `steps` frames long.
fn connect_all(
    harness: &mut Harness<'_, App>,
    fakes: &Fakes,
    steps: usize,
) -> Result<(), Box<dyn Error>> {
    for _ in 0..steps {
        for fake in fakes.borrow_mut().iter_mut() {
            for command in fake.commands.try_iter() {
                if matches!(command, DbCommand::Connect(_)) {
                    fake.events.send(Event::Connected {
                        server: "fake".to_owned(),
                    })?;
                    fake.connected = true;
                }
            }
        }
        harness.step();
    }
    let open = fakes.borrow().iter().filter(|fake| fake.connected).count();
    if open != fakes.borrow().len() {
        return Err(format!("only {open} of {} links answered", fakes.borrow().len()).into());
    }
    Ok(())
}

/// The text the last frame painted.
fn painted<S>(harness: &Harness<'_, S>) -> Vec<String> {
    painted_at(harness)
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

/// The text the last frame painted, with where.
fn painted_at<S>(harness: &Harness<'_, S>) -> Vec<(String, egui::Rect)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                clipped.shape.visual_bounding_rect(),
            )),
            _ => None,
        })
        .collect()
}

/// The highest row number in the grid's number column: the last row the frame drew.
/// The number column is [`ROW_NUMBER_WIDTH`] points wide at the left of the table.
fn last_row_drawn<S>(harness: &Harness<'_, S>) -> usize {
    painted_at(harness)
        .iter()
        .filter(|(_, rect)| rect.max.x <= 52.0)
        .filter_map(|(text, _)| text.parse::<usize>().ok())
        .max()
        .unwrap_or(0)
}

/// The load the frame scenarios run: [`LINKS`] links and [`TABS`] tabs, or what `PERF_LINKS`
/// and `PERF_TABS` ask for. Fails when either is not a positive number.
fn knobs() -> Result<(usize, usize), Box<dyn Error>> {
    let links = positive("PERF_LINKS", env::var("PERF_LINKS").ok().as_deref())?.unwrap_or(LINKS);
    let tabs = positive("PERF_TABS", env::var("PERF_TABS").ok().as_deref())?.unwrap_or(TABS);
    Ok((links, tabs))
}

/// Frame time of an idle app holding its links and tabs.
/// Fails when the window does not show the query of the tab the store opened.
fn idle_with_load(frames: usize) -> Result<serde_json::Value, Box<dyn Error>> {
    let (links, tabs) = knobs()?;
    let (mut harness, fakes) = fake_app(load_store(links, tabs, links)?)?;
    connect_all(&mut harness, &fakes, 4)?;
    let timings = time_frames(&mut harness, frames);
    let shown = painted(&harness)
        .iter()
        .any(|text| text.contains("select 0"));
    if !shown {
        return Err("the query of the tab the store opened is not on screen".into());
    }
    Ok(frame_line(
        "idle_20_links_50_tabs",
        links,
        tabs,
        APP_BUDGET_MS,
        timings,
    ))
}

/// Frame time of an idle app whose tab bar holds its tabs over `PERF_PROFILES` saved profiles, of
/// which it only holds [`LINKS`] open. Fails when the window does not show the query of the tab the
/// store opened.
fn idle_tab_bar(frames: usize) -> Result<serde_json::Value, Box<dyn Error>> {
    let (links, tabs) = knobs()?;
    let profiles = positive("PERF_PROFILES", env::var("PERF_PROFILES").ok().as_deref())?
        .unwrap_or(STORE_PROFILES)
        .max(links);
    let (mut harness, fakes) = fake_app(load_store(links, tabs, profiles)?)?;
    connect_all(&mut harness, &fakes, 4)?;
    let timings = time_frames(&mut harness, frames);
    let shown = painted(&harness)
        .iter()
        .any(|text| text.contains("select 0"));
    if !shown {
        return Err("the query of the tab the store opened is not on screen".into());
    }
    Ok(frame_line(
        "idle_1k_profiles_50_tabs",
        links,
        tabs,
        IDLE_BAR_BUDGET_MS,
        timings,
    ))
}

/// Frame time of switching to another tab every frame, `tabs` tabs open.
/// Fails when the tab a switch chose is not the one on screen afterwards.
fn tab_switch(frames: usize) -> Result<serde_json::Value, Box<dyn Error>> {
    let (links, tabs) = knobs()?;
    let (mut harness, fakes) = fake_app(load_store(links, tabs, links)?)?;
    connect_all(&mut harness, &fakes, 4)?;
    let mut timings = Vec::with_capacity(frames);
    for frame in 0..frames {
        let chosen = (frame + 1) % tabs;
        harness
            .query_by_label(&format!("{TAB_TITLE} {chosen}"))
            .ok_or_else(|| format!("`{TAB_TITLE} {chosen}` is not on screen"))?
            .click();
        let started = Instant::now();
        harness.step();
        timings.push(started.elapsed());
        if frame + 1 == frames {
            let shown = painted(&harness)
                .iter()
                .any(|text| text.contains(&format!("select {chosen}")));
            if !shown {
                return Err(format!("the switch to tab {chosen} did not show its query").into());
            }
        }
    }
    Ok(frame_line(
        "tab_switch_50_tabs",
        links,
        tabs,
        APP_BUDGET_MS,
        timings,
    ))
}

/// Closes every tab but the one the bar keeps, one click per frame.
fn close_all_tabs(harness: &mut Harness<'_, App>, tabs: usize) -> Result<(), Box<dyn Error>> {
    for _ in 1..tabs {
        harness
            .query_all_by_label(CLOSE_TAB)
            .next()
            .ok_or_else(|| format!("`{CLOSE_TAB}` is not on screen"))?
            .click();
        harness.step();
    }
    Ok(())
}

/// RSS and threads at start, with [`LINKS`] links and [`TABS`] tabs open, after closing the tabs,
/// and after the app is dropped with its links.
fn rss_open_close() -> Result<serde_json::Value, Box<dyn Error>> {
    let (links, tabs) = knobs()?;
    let start_rss = rss_kib()?;
    let start_threads = thread_count()?;
    let (mut harness, fakes) = fake_app(load_store(links, tabs, links)?)?;
    connect_all(&mut harness, &fakes, 4)?;
    let open_rss = rss_kib()?;
    let open_threads = thread_count()?;
    close_all_tabs(&mut harness, tabs)?;
    for _ in 0..4 {
        harness.step();
    }
    let tabs_closed_rss = rss_kib()?;
    drop(harness);
    let closed_rss = rss_kib()?;
    let closed_threads = thread_count()?;
    Ok(serde_json::json!({
        "scenario": "rss_open_close",
        "links": links,
        "tabs": tabs,
        "rss_start_kib": start_rss,
        "rss_open_kib": open_rss,
        "rss_tabs_closed_kib": tabs_closed_rss,
        "rss_all_closed_kib": closed_rss,
        "open_percent_of_start": round((open_rss as f64 / start_rss as f64) * 100.0),
        "closed_percent_of_start": round((closed_rss as f64 / start_rss as f64) * 100.0),
        "threads_start": start_threads,
        "threads_open": open_threads,
        "threads_all_closed": closed_threads,
    }))
}

/// Threads and RSS of this process as real links to the local servers open, five at a time.
/// Fails when the threads do not grow with the links: a link without a thread is not this scenario.
fn threads_real_links() -> Result<serde_json::Value, Box<dyn Error>> {
    let links = positive("PERF_LINKS", env::var("PERF_LINKS").ok().as_deref())?.unwrap_or(LINKS);
    let start_rss = rss_kib()?;
    let start_threads = thread_count()?;
    let mut harness = real_app(load_store(links, TABS, links)?);
    let mut steps = Vec::new();
    let mut opened = Vec::new();
    for batch in 1..=links.div_ceil(5) {
        for _ in 0..12 {
            harness.step();
            // Real time for the connects to land: a step is a millisecond of CPU, a connect is not.
            std::thread::sleep(Duration::from_millis(50));
        }
        let threads = thread_count()?;
        opened.push(serde_json::json!({
            "links": (batch * 5).min(links),
            "threads": threads,
            "rss_kib": rss_kib()?,
        }));
        steps.push(threads);
    }
    for _ in 0..12 {
        harness.step();
    }
    let shown = painted(&harness);
    let listed = shown.iter().filter(|text| text.contains("Link ")).count();
    let databases = shown.iter().filter(|text| text.contains("master")).count();
    if env::var("PERF_DEBUG").is_ok() {
        eprintln!("painted: {:?}", &shown[..shown.len().min(60)]);
    }
    drop(harness);
    std::thread::sleep(Duration::from_secs(2));
    let after_threads = thread_count()?;
    let after_rss = rss_kib()?;
    if steps.last().copied().unwrap_or(0) <= start_threads {
        return Err("opening links added no threads".into());
    }
    Ok(serde_json::json!({
        "scenario": "threads_real_links",
        "links": links,
        "tabs": TABS,
        "start_threads": start_threads,
        "start_rss_kib": start_rss,
        "per_batch": opened,
        "threads_per_link": round((steps.last().copied().unwrap_or(0) - start_threads) as f64 / links as f64),
        "profiles_on_screen": listed,
        "databases_on_screen": databases,
        "after_close_threads": after_threads,
        "after_close_rss_kib": after_rss,
    }))
}

/// A set of `rows` × `columns` numbers, wide enough that the format groups their thousands.
fn number_set(rows: usize, columns: usize) -> Result<ResultSet, Box<dyn Error>> {
    let mut rs = ResultSet::new(
        (0..columns)
            .map(|col| ColumnMeta {
                name: format!("n{col}"),
                type_name: "int".to_owned(),
            })
            .collect(),
    );
    for row in 0..rows {
        for col in 0..columns {
            rs.push_cell(|out| {
                use std::fmt::Write as _;
                write!(
                    out,
                    "{}",
                    1_234_567 - i64::from(row as u32) * 7 + i64::from(col as u32)
                )
                .is_ok()
            })?;
        }
    }
    Ok(rs)
}

/// The grid of a [`GRID_ROWS`]-row set scrolled through with [`NumberFormat::Comma`] on: RSS before
/// and after, and the frame time of the scroll. Reports how far it got.
///
/// The format goes into the [`GridView`] as well as the widths: it is the grid drawing with a
/// non-default format that builds a display form per cell, which is what the scenario measures.
///
/// `warm` reads every cell of the set before the count starts. A set of a million rows is built in
/// blocks the allocator hands out lazily, so the scroll itself faults the pages of the store in:
/// that is the set becoming resident, and not anything the frames keep. `grid_forms_1m` counts it,
/// `grid_forms_1m_warm` leaves it out and measures only what a scroll of the grid holds on to.
fn grid_forms(frames: usize, warm: bool) -> Result<serde_json::Value, Box<dyn Error>> {
    let formats = CellFormat {
        numbers: NumberFormat::Comma,
        ..CellFormat::default()
    };
    let built = Instant::now();
    let rs = number_set(GRID_ROWS, GRID_COLUMNS)?;
    let build_ms = built.elapsed().as_secs_f64() * 1_000.0;
    let mut widths = column_widths(
        &rs,
        SAMPLE_ROWS,
        CHAR_WIDTH,
        MIN_WIDTH,
        MAX_WIDTH,
        formats,
        false,
    );
    let mut forms = Forms::default();
    if warm {
        for row in 0..GRID_ROWS {
            for col in 0..GRID_COLUMNS {
                rs.cell(row, col);
            }
        }
    }
    let view = GridView {
        formats,
        ..GridView::default()
    };
    let mut harness = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, page: &mut f32| {
            if *page > 0.0 {
                ui.scroll_with_delta_animation(
                    egui::vec2(0.0, -*page),
                    egui::style::ScrollAnimation::none(),
                );
            }
            show_grid(ui, &rs, &mut widths, None, &view, &mut forms);
        },
        0.0,
    );
    harness.step();
    let before_rss = rss_kib()?;
    *harness.state_mut() = PAGE_POINTS;
    let mut timings = Vec::with_capacity(frames);
    let mut last_row = 0_usize;
    let mut curve = Vec::new();
    for frame in 0..frames {
        let started = Instant::now();
        harness.step();
        timings.push(started.elapsed());
        let shown = last_row_drawn(&harness);
        if shown > last_row {
            last_row = shown;
        }
        if frame % 2_000 == 1_999 {
            curve.push(serde_json::json!({
                "frames": frame + 1,
                "last_row": last_row,
                "rss_kib": rss_kib()?,
            }));
        }
        if last_row >= GRID_ROWS {
            break;
        }
    }
    let after_rss = rss_kib()?;
    let drawn = timings.len();
    let (median, p95, max) = summarize(timings);
    Ok(serde_json::json!({
        "scenario": if warm { "grid_forms_1m_warm" } else { "grid_forms_1m" },
        "rows": GRID_ROWS,
        "columns": GRID_COLUMNS,
        "warm": warm,
        "format": "comma",
        "n": drawn,
        "build_ms": round(build_ms),
        "median_ms": round(median),
        "p95_ms": round(p95),
        "max_ms": round(max),
        "last_row": last_row,
        "rss_before_kib": before_rss,
        "rss_after_kib": after_rss,
        "rss_growth_kib": after_rss - before_rss,
        "kib_per_row_drawn": round(
            (after_rss - before_rss) as f64 / last_row.max(1) as f64,
        ),
        "curve": curve,
    }))
}

/// Writes `rows` history rows of one server and database in one transaction.
fn seed_history(path: &std::path::Path, rows: usize) -> Result<(), Box<dyn Error>> {
    let conn = rusqlite::Connection::open(path)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64);
    let transaction = conn.unchecked_transaction()?;
    for row in 0..rows {
        transaction.execute(
            "INSERT INTO history \
                 (server_name, \"database\", sql, first_run, last_run, run_count, favorite) \
             VALUES (?, ?, ?, ?, ?, 1, 0)",
            rusqlite::params![
                "127.0.0.1",
                "Sales",
                format!("select {row} /* seeded */"),
                now,
                now
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

/// Startup on a file store of [`STORE_PROFILES`] profiles and [`STORE_HISTORY`] history rows:
/// store open, app build, first frame, then the idle frame with that many profiles in the tree.
fn startup() -> Result<serde_json::Value, Box<dyn Error>> {
    let profiles = positive("PERF_PROFILES", env::var("PERF_PROFILES").ok().as_deref())?
        .unwrap_or(STORE_PROFILES);
    let dir: PathBuf = env::temp_dir().join(format!("osprey-perf-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let path = dir.join("store.sqlite3");
    let seeded = Instant::now();
    {
        let store = Store::open(&path)?;
        for index in 0..profiles {
            let mut profile = link_profile(index);
            profile.name = format!("Seed {index:04}");
            store.save_profile(&profile)?;
        }
        seed_history(&path, STORE_HISTORY)?;
    }
    let seed_ms = seeded.elapsed().as_secs_f64() * 1_000.0;
    let opened = Instant::now();
    let store = Store::open(&path)?;
    let open_ms = opened.elapsed().as_secs_f64() * 1_000.0;
    let built = Instant::now();
    let (mut harness, _fakes) = fake_app(store)?;
    let build_ms = built.elapsed().as_secs_f64() * 1_000.0;
    let framed = Instant::now();
    harness.step();
    let first_frame_ms = framed.elapsed().as_secs_f64() * 1_000.0;
    let (median, p95, max) = summarize(time_frames(&mut harness, 60));
    let file_kib = fs::metadata(&path)
        .map(|meta| meta.len() / 1024)
        .unwrap_or(0);
    fs::remove_dir_all(&dir)?;
    Ok(serde_json::json!({
        "scenario": "startup_1k_100k",
        "profiles": profiles,
        "history": STORE_HISTORY,
        "store_kib": file_kib,
        "seed_ms": round(seed_ms),
        "store_open_ms": round(open_ms),
        "app_build_ms": round(build_ms),
        "first_frame_ms": round(first_frame_ms),
        "idle_median_ms": round(median),
        "idle_p95_ms": round(p95),
        "idle_max_ms": round(max),
        "idle_budget_ms": IDLE_TREE_BUDGET_MS,
        "idle_over": p95 > IDLE_TREE_BUDGET_MS,
    }))
}

/// Whether the frame just drawn asked for another one at once.
fn repaint_now(harness: &Harness<'_, App>) -> bool {
    harness
        .output()
        .viewport_output
        .get(&ViewportId::ROOT)
        .is_some_and(|viewport| viewport.repaint_delay == Duration::ZERO)
}

/// The app with [`LINKS`] links and [`TABS`] tabs, then nothing: how many frames it draws itself,
/// how many of a 10 s idle window it asks for, and which call sites ask.
fn idle_repaints() -> Result<serde_json::Value, Box<dyn Error>> {
    let (links, tabs) = knobs()?;
    let (mut harness, fakes) = fake_app(load_store(links, tabs, links)?)?;
    connect_all(&mut harness, &fakes, 4)?;
    harness.run_steps(4);
    let settled = harness.try_run_realtime();
    let frames_to_idle = match &settled {
        Ok(steps) => *steps,
        Err(err) => err.steps_to_settle.unwrap_or(u64::MAX),
    };
    let mut causes: BTreeMap<String, usize> = BTreeMap::new();
    let mut asked = 0_usize;
    let window = IDLE_SECONDS * STEP_DT.recip() as usize;
    let started = Instant::now();
    for _ in 0..window {
        harness.step();
        if repaint_now(&harness) {
            asked += 1;
        }
        for cause in harness.ctx.repaint_causes() {
            *causes
                .entry(format!("{}:{}", cause.file, cause.line))
                .or_insert(0) += 1;
        }
    }
    let wall_ms = started.elapsed().as_secs_f64() * 1_000.0;
    let sites: Vec<(&String, &usize)> = causes.iter().collect();
    let app = sites
        .iter()
        .filter(|(site, _)| site.contains("osprey") || site.contains("src/ui"))
        .count();
    Ok(serde_json::json!({
        "scenario": "idle_repaints",
        "links": links,
        "tabs": tabs,
        "frames_to_idle": frames_to_idle,
        "window_frames": window,
        "window_immediate_repaints": asked,
        "window_wall_ms": round(wall_ms),
        "ms_per_frame": round(wall_ms / window as f64),
        "app_repaint_sites": app,
        "repaint_sites": sites
            .iter()
            .map(|(site, hits)| serde_json::json!({ "site": site, "frames": hits }))
            .collect::<Vec<_>>(),
        "settled": settled.is_ok(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // a default run that pays for the 1 000 000-row scroll, or that needs the scratch servers, stops
    // being the quick check the card asks for.
    #[test]
    fn the_default_run_skips_the_long_scenario_and_the_server_scenario() {
        let default: Vec<&str> = SCENARIOS
            .iter()
            .filter(|scenario| scenario.wanted(None))
            .map(|scenario| scenario.name)
            .collect();
        assert_eq!(
            default,
            [
                "rss_open_close",
                "idle_20_links_50_tabs",
                "tab_switch_50_tabs",
                "idle_1k_profiles_50_tabs",
                "startup_1k_100k",
                "idle_repaints",
            ]
        );
    }

    // a `PERF_ONLY` name that matches nothing would run the default set instead of what was asked,
    // and the scenario named would still be skipped as not a default one.
    #[test]
    fn perf_only_runs_the_named_scenario_even_when_it_is_not_a_default_one() {
        assert!(check_only(Some("grid_forms_1m")).is_ok());
        assert!(check_only(Some("threads_real_links")).is_ok());
        assert!(check_only(Some("nope")).is_err());
        let grid = SCENARIOS
            .iter()
            .find(|scenario| scenario.name == "grid_forms_1m")
            .unwrap();
        assert!(grid.wanted(Some("grid_forms_1m")));
        assert!(!grid.wanted(None));
        assert!(!grid.wanted(Some("idle_repaints")));
    }

    // a knob of garbage or zero silently runs a scenario that measures nothing, and PERF_LINKS=0
    // divides by zero while the store is filled.
    #[test]
    fn an_env_number_is_a_positive_number_or_absent() {
        assert_eq!(positive("PERF_RUNS", None), Ok(None));
        assert_eq!(positive("PERF_RUNS", Some("7")), Ok(Some(7)));
        assert!(positive("PERF_RUNS", Some("0")).is_err());
        assert!(positive("PERF_LINKS", Some("x")).is_err());
        assert!(positive("PERF_TABS", Some("-3")).is_err());
        assert!(positive("PERF_PROFILES", Some("")).is_err());
    }

    // the report reads these keys off every frame line; a rename in one scenario breaks the table.
    #[test]
    fn a_frame_line_has_the_keys_of_perf_frames_plus_the_load() {
        let line = frame_line(
            "idle_20_links_50_tabs",
            20,
            50,
            APP_BUDGET_MS,
            vec![Duration::from_millis(1); 20],
        );
        let mut keys: Vec<&str> = line
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "budget_ms",
                "links",
                "max_ms",
                "median_ms",
                "n",
                "over",
                "p95_ms",
                "scenario",
                "tabs",
            ]
        );
    }

    // the baselines the next round compares are these ranks: an off-by-one p95, or an even-n median
    // that takes one value instead of the middle two, corrupts every frame scenario silently.
    #[test]
    fn a_frame_line_reports_the_median_p95_and_max_of_its_sample() {
        let twenty = frame_line(
            "idle_20_links_50_tabs",
            20,
            50,
            APP_BUDGET_MS,
            (1..=20).map(Duration::from_millis).collect(),
        );
        assert_eq!(twenty["n"], 20);
        assert_eq!(twenty["median_ms"], 10.5);
        assert_eq!(twenty["p95_ms"], 19.0);
        assert_eq!(twenty["max_ms"], 20.0);
        let one = frame_line(
            "idle_20_links_50_tabs",
            20,
            50,
            APP_BUDGET_MS,
            vec![Duration::from_millis(3)],
        );
        assert_eq!(one["median_ms"], 3.0);
        assert_eq!(one["p95_ms"], 3.0);
        assert_eq!(one["max_ms"], 3.0);
    }

    // `over` is the p95 against the budget: one that reads the max, or a flipped comparison, marks a
    // run of late frames fine or a good run over.
    #[test]
    fn over_is_the_p95_against_the_budget() {
        let every_frame_late = frame_line(
            "tab_switch_50_tabs",
            20,
            50,
            APP_BUDGET_MS,
            (1..=20).map(Duration::from_millis).collect(),
        );
        assert!(every_frame_late["over"].as_bool().unwrap());
        let one_late_frame = frame_line(
            "tab_switch_50_tabs",
            20,
            50,
            APP_BUDGET_MS,
            (0..20)
                .map(|frame| {
                    if frame == 0 {
                        Duration::from_millis(100)
                    } else {
                        Duration::from_millis(1)
                    }
                })
                .collect(),
        );
        assert_eq!(one_late_frame["max_ms"], 100.0);
        assert!(!one_late_frame["over"].as_bool().unwrap());
    }
}
