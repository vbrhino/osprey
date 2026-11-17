//! Performance suite for the widgets that scale with data (the result grid, the key tree, the object tree)
//! and for the whole app frame: five connections streaming, a million rows idle, a 5 000 character editor,
//! a 50 000-line script scrolled and typed into.
//! The app scenarios run on fake database threads and an in-memory store: no network, no file.
//!
//! `cargo run --release --example perf_frames`. It reports and never gates: a scenario whose p95 frame
//! time is over its budget is marked `over`, the exit code stays 0. `PERF_RUNS` sets the frames per
//! scenario, `PERF_ONLY=<name>` runs one scenario, `PERF_OUT=<file>` also appends the JSON lines to that
//! file. A frame is one `Harness::step`; no GPU renders it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::env;
use std::error::Error;
use std::fs::OpenOptions;
use std::io::Write;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use osprey::ai::runner::AiHandle;
use osprey::conn::config::ConnConfig;
use osprey::db::catalog::{DbObject, Item, Node, ObjectKind};
use osprey::db::protocol::{Command, Event};
use osprey::db::worker::WorkerHandle;
use osprey::es::worker::EsHandle;
use osprey::kv::protocol::KvCommand;
use osprey::kv::worker::KvHandle;
use osprey::model::format::CellFormat;
use osprey::model::result::{ColumnMeta, ResultSet};
use osprey::pulsar::worker::PulsarHandle;
use osprey::store::db::Store;
use osprey::store::profiles::{Auth, Environment, Kind, Profile};
use osprey::store::secrets::SecretError;
use osprey::store::settings::TreeView;
use osprey::ui::app::{App, Keychain};
use osprey::ui::editor::Editor;
use osprey::ui::explorer::{Explorer, ExplorerAction, GROUPED_KINDS, KindChips, name_of};
use osprey::ui::grid::{Forms, GridView, column_widths, show_grid};
use osprey::ui::key_tree::{KeyTree, KeyTreeAction};
use osprey::ui::theme;
use osprey::ui::tree::TreeCtx;

/// Rows of the wide grid.
const WIDE_ROWS: usize = 100_000;
/// Columns of the wide grid.
const WIDE_COLUMNS: usize = 200;
/// Rows of the big-cells grid.
const BIG_ROWS: usize = 50;
/// Columns of the big-cells grid.
const BIG_COLUMNS: usize = 4;
/// Bytes of text in one big cell.
const BIG_CELL_BYTES: usize = 1_000_000;
/// Keys under the root of the key tree.
const KEYS: usize = 10_000;
/// Tables in the schema of the object tree.
const TABLES: usize = 10_000;
/// Points the wide grid scrolls down, or right, per frame.
const SCROLL_POINTS: f32 = 300.0;
/// Rows the column widths are sampled from.
const SAMPLE_ROWS: usize = 100;
/// Width of one character in points, for the column widths.
const CHAR_WIDTH: f32 = 7.0;
/// Narrowest column.
const MIN_WIDTH: f32 = 32.0;
/// Widest column.
const MAX_WIDTH: f32 = 400.0;
/// Size of the window the widgets are drawn in.
const WINDOW: [f32; 2] = [1280.0, 720.0];
/// Database, schema and branch of the object tree.
const DATABASE: &str = "Sales";
const SCHEMA: &str = "dbo";
/// Text a big cell repeats.
const FILLER: &str = "lorem ipsum dolor sit amet ";
/// Connections that stream at once in `app_stream_5_links`.
const LINKS: usize = 5;
/// Rows each streaming connection delivers per frame.
const CHUNK_ROWS: usize = 2_000;
/// Columns of a streamed or loaded result set.
const APP_COLUMNS: usize = 8;
/// Rows of the loaded set of `app_idle_1m`.
const IDLE_ROWS: usize = 1_000_000;
/// Rows per chunk while `app_idle_1m` loads its set.
const IDLE_CHUNK_ROWS: usize = 10_000;
/// Characters in the editor of `editor_type_5k` before the first measured keystroke.
const EDITOR_CHARS: usize = 5_000;
/// Lines of the script of `editor_scroll_50k` and `editor_type_50k`.
const SCRIPT_LINES: usize = 50_000;
/// A line of that script: keywords, a string, a number, a comment.
const SCRIPT_LINE: &str = "select a, 'b' from dbo.t where (id = 1) -- note\n";
/// Where `editor_type_50k` clicks to put the cursor in the script, below the editor's buttons.
const SCRIPT_CLICK: egui::Pos2 = egui::pos2(200.0, 80.0);
/// The query every app scenario runs.
const QUERY: &str = "select 1";
/// A line of the editor text.
const EDITOR_LINE: &str = "select a, b, c from dbo.orders where id = 1\n";
/// The p95 budget of an app frame, in milliseconds.
const APP_BUDGET_MS: f64 = 16.0;

/// One scenario: its name, the rows or keys it draws, its frames and its p95 budget in milliseconds.
struct Scenario {
    name: &'static str,
    n: usize,
    frames: usize,
    budget_ms: f64,
}

/// Every scenario, in run order.
const SCENARIOS: [Scenario; 10] = [
    Scenario {
        name: "grid_wide_scroll",
        n: WIDE_ROWS,
        frames: 60,
        budget_ms: 8.0,
    },
    Scenario {
        name: "grid_wide_hscroll",
        n: WIDE_ROWS,
        frames: 60,
        budget_ms: 8.0,
    },
    Scenario {
        name: "grid_big_cells",
        n: BIG_ROWS,
        frames: 30,
        budget_ms: 16.0,
    },
    Scenario {
        name: "key_tree_10k",
        n: KEYS,
        frames: 30,
        budget_ms: 4.0,
    },
    Scenario {
        name: "explorer_10k",
        n: TABLES,
        frames: 30,
        budget_ms: 4.0,
    },
    Scenario {
        name: "app_stream_5_links",
        n: LINKS * CHUNK_ROWS,
        frames: 60,
        budget_ms: APP_BUDGET_MS,
    },
    Scenario {
        name: "app_idle_1m",
        n: IDLE_ROWS,
        frames: 60,
        budget_ms: APP_BUDGET_MS,
    },
    Scenario {
        name: "editor_type_5k",
        n: EDITOR_CHARS,
        frames: 60,
        budget_ms: APP_BUDGET_MS,
    },
    Scenario {
        name: "editor_scroll_50k",
        n: SCRIPT_LINES,
        frames: 60,
        budget_ms: APP_BUDGET_MS,
    },
    Scenario {
        name: "editor_type_50k",
        n: SCRIPT_LINES,
        frames: 60,
        budget_ms: APP_BUDGET_MS,
    },
];

/// Timings of one scenario, in milliseconds.
struct Stats {
    median_ms: f64,
    p95_ms: f64,
    max_ms: f64,
}

/// What the key tree harness keeps between frames: the tree and what its frames asked for.
struct KeyTreeState {
    tree: KeyTree,
    actions: Vec<KeyTreeAction>,
}

/// What the object tree harness keeps between frames: the tree, what its last frames asked for, and
/// the kinds the app's grouped chip row lights.
struct ExplorerState {
    explorer: Explorer,
    actions: Vec<ExplorerAction>,
    kinds: KindChips,
}

/// Runs the selected scenarios, printing a JSON line per scenario to stdout and a table to stderr.
fn main() -> Result<(), Box<dyn Error>> {
    let only = env::var("PERF_ONLY").ok();
    check_only(only.as_deref())?;
    let frames_override = parse_frames(env::var("PERF_RUNS").ok().as_deref())?;
    let mut out = match env::var("PERF_OUT") {
        Ok(path) => Some(OpenOptions::new().create(true).append(true).open(path)?),
        Err(_) => None,
    };

    eprintln!(
        "{:<16} {:>9} {:>4} {:>10} {:>10} {:>10} {:>10}  over",
        "scenario", "n", "runs", "median_ms", "p95_ms", "max_ms", "budget_ms"
    );
    for scenario in &SCENARIOS {
        if only.as_deref().is_some_and(|name| name != scenario.name) {
            continue;
        }
        let frames = frames_override.unwrap_or(scenario.frames);
        let stats = summarize(run(scenario, frames)?);
        let over = is_over(&stats, scenario);
        let line = json_line(scenario, &stats, over);
        println!("{line}");
        if let Some(file) = out.as_mut() {
            writeln!(file, "{line}")?;
        }
        eprintln!(
            "{:<16} {:>9} {:>4} {:>10.1} {:>10.1} {:>10.1} {:>10.1}  {}",
            scenario.name,
            scenario.n,
            frames,
            stats.median_ms,
            stats.p95_ms,
            stats.max_ms,
            scenario.budget_ms,
            if over { "OVER" } else { "ok" }
        );
    }
    Ok(())
}

/// Fails when `only` names no scenario.
fn check_only(only: Option<&str>) -> Result<(), String> {
    match only {
        Some(name) if !SCENARIOS.iter().any(|scenario| scenario.name == name) => {
            Err(format!("PERF_ONLY: unknown scenario `{name}`"))
        }
        _ => Ok(()),
    }
}

/// The frames per scenario `PERF_RUNS` asks for; fails when it is not a positive number.
fn parse_frames(value: Option<&str>) -> Result<Option<usize>, String> {
    match value {
        None => Ok(None),
        Some(value) => match value.parse::<usize>() {
            Ok(frames) if frames > 0 => Ok(Some(frames)),
            _ => Err(format!("PERF_RUNS: `{value}` is not a positive number")),
        },
    }
}

/// Whether the p95 of `stats` exceeds the budget of `scenario`.
fn is_over(stats: &Stats, scenario: &Scenario) -> bool {
    stats.p95_ms > scenario.budget_ms
}

/// The frame timings of `scenario` over `frames` frames.
fn run(scenario: &Scenario, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    match scenario.name {
        "grid_wide_scroll" => grid_wide_scroll(scenario.n, WIDE_COLUMNS, frames),
        "grid_wide_hscroll" => grid_wide_hscroll(scenario.n, WIDE_COLUMNS, frames),
        "grid_big_cells" => grid_big_cells(scenario.n, BIG_COLUMNS, BIG_CELL_BYTES, frames),
        "key_tree_10k" => key_tree(scenario.n, frames),
        "explorer_10k" => explorer(scenario.n, frames),
        "app_stream_5_links" => app_stream(LINKS, CHUNK_ROWS, frames),
        "app_idle_1m" => app_idle(scenario.n, frames),
        "editor_type_5k" => editor_type(scenario.n, frames),
        "editor_scroll_50k" => editor_scroll(scenario.n, frames),
        "editor_type_50k" => editor_type_script(scenario.n, frames),
        other => Err(format!("no runner for scenario `{other}`").into()),
    }
}

/// Median, nearest-rank p95 and max of `timings`, in milliseconds.
fn summarize(mut timings: Vec<Duration>) -> Stats {
    timings.sort();
    let ms = |at: usize| timings[at].as_secs_f64() * 1_000.0;
    let last = timings.len() - 1;
    let median = if timings.len() % 2 == 1 {
        ms(last / 2)
    } else {
        (ms(last / 2) + ms(last / 2 + 1)) / 2.0
    };
    let p95_rank = (timings.len() as f64 * 0.95).ceil() as usize;
    Stats {
        median_ms: median,
        p95_ms: ms(p95_rank.clamp(1, timings.len()) - 1),
        max_ms: ms(last),
    }
}

/// The JSON line of one scenario.
fn json_line(scenario: &Scenario, stats: &Stats, over: bool) -> String {
    let round = |value: f64| (value * 100.0).round() / 100.0;
    serde_json::json!({
        "scenario": scenario.name,
        "n": scenario.n,
        "median_ms": round(stats.median_ms),
        "p95_ms": round(stats.p95_ms),
        "max_ms": round(stats.max_ms),
        "budget_ms": scenario.budget_ms,
        "over": over,
    })
    .to_string()
}

/// A grid of `rows` × `columns` short cells scrolled down [`SCROLL_POINTS`] per frame.
/// Fails when the last frame still shows the first rows: a grid that did not scroll is not the scenario.
fn grid_wide_scroll(
    rows: usize,
    columns: usize,
    frames: usize,
) -> Result<Vec<Duration>, Box<dyn Error>> {
    let rs = wide_set(rows, columns)?;
    let mut forms = Forms::default();
    let mut widths = column_widths(
        &rs,
        SAMPLE_ROWS,
        CHAR_WIDTH,
        MIN_WIDTH,
        MAX_WIDTH,
        CellFormat::default(),
        false,
    );
    let view = GridView::default();
    let mut harness = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, scrolling: &mut bool| {
            if *scrolling {
                ui.scroll_with_delta_animation(
                    egui::vec2(0.0, -SCROLL_POINTS),
                    egui::style::ScrollAnimation::none(),
                );
            }
            show_grid(ui, &rs, &mut widths, None, &view, &mut forms);
        },
        false,
    );
    harness.step();
    *harness.state_mut() = true;
    let timings = time_frames(&mut harness, frames);
    let first_row = painted(&harness)
        .iter()
        .filter_map(|(text, _)| text.parse::<usize>().ok())
        .min();
    match first_row {
        Some(first) if first > frames => Ok(timings),
        other => Err(format!("the grid did not scroll: first row on screen is {other:?}").into()),
    }
}

/// A grid of `rows` × `columns` short cells scrolled right [`SCROLL_POINTS`] per frame.
/// Fails when the last frame still shows the first column: a grid that did not scroll is not the scenario.
fn grid_wide_hscroll(
    rows: usize,
    columns: usize,
    frames: usize,
) -> Result<Vec<Duration>, Box<dyn Error>> {
    let rs = wide_set(rows, columns)?;
    let mut forms = Forms::default();
    let mut widths = column_widths(
        &rs,
        SAMPLE_ROWS,
        CHAR_WIDTH,
        MIN_WIDTH,
        MAX_WIDTH,
        CellFormat::default(),
        false,
    );
    let view = GridView::default();
    let mut harness = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, scrolling: &mut bool| {
            if *scrolling {
                ui.scroll_with_delta_animation(
                    egui::vec2(-SCROLL_POINTS, 0.0),
                    egui::style::ScrollAnimation::none(),
                );
            }
            show_grid(ui, &rs, &mut widths, None, &view, &mut forms);
        },
        false,
    );
    harness.step();
    *harness.state_mut() = true;
    let timings = time_frames(&mut harness, frames);
    let first_column = painted(&harness)
        .iter()
        .filter_map(|(text, _)| text.strip_prefix('c')?.parse::<usize>().ok())
        .min();
    match first_column {
        Some(first) if first > frames => Ok(timings),
        other => {
            Err(format!("the grid did not scroll: first column on screen is {other:?}").into())
        }
    }
}

/// A grid of `rows` × `columns` cells of `cell_bytes` bytes each, drawn without scrolling.
/// Fails when no cell text reaches the screen.
fn grid_big_cells(
    rows: usize,
    columns: usize,
    cell_bytes: usize,
    frames: usize,
) -> Result<Vec<Duration>, Box<dyn Error>> {
    let filler = FILLER.repeat(cell_bytes / FILLER.len() + 1);
    let text = &filler[..cell_bytes];
    let mut rs = ResultSet::new(columns_meta(columns));
    for _ in 0..rows * columns {
        rs.push_cell(|out| {
            out.push_str(text);
            true
        })?;
    }
    let mut forms = Forms::default();
    let mut widths = column_widths(
        &rs,
        SAMPLE_ROWS,
        CHAR_WIDTH,
        MIN_WIDTH,
        MAX_WIDTH,
        CellFormat::default(),
        false,
    );
    let view = GridView::default();
    let mut harness = Harness::builder().with_size(WINDOW).build_ui(|ui| {
        show_grid(ui, &rs, &mut widths, None, &view, &mut forms);
    });
    harness.step();
    let timings = time_frames(&mut harness, frames);
    if painted(&harness)
        .iter()
        .any(|(shown, _)| shown.starts_with(FILLER))
    {
        Ok(timings)
    } else {
        Err("no big cell reached the screen".into())
    }
}

/// A key tree with `keys` keys under its root, drawn `frames` times.
/// Fails when the first key is not on screen.
fn key_tree(keys: usize, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    let mut harness = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, state: &mut KeyTreeState| {
            let shown = state.tree.show(ui);
            state.actions.extend(shown);
        },
        KeyTreeState {
            tree: KeyTree::new(),
            actions: Vec::new(),
        },
    );
    let asked = std::mem::take(&mut harness.state_mut().actions);
    let Some(KeyTreeAction::Send(KvCommand::Scan { request_id, prefix })) =
        asked.into_iter().next()
    else {
        return Err("a new key tree asks for the scan of its root".into());
    };
    let answer = Event::KeysScanned {
        request_id,
        prefix,
        keys: names("key", keys),
        complete: true,
    };
    if !harness.state_mut().tree.apply(&answer) {
        return Err("the key tree did not take the scan".into());
    }
    harness.step();
    let timings = time_frames(&mut harness, frames);
    if painted(&harness)
        .iter()
        .any(|(shown, _)| shown == &name("key", 0))
    {
        Ok(timings)
    } else {
        Err("the first key is not on screen".into())
    }
}

/// An object tree with `tables` tables in one schema, opened down to them, drawn `frames` times.
/// Fails when the first table is not on screen.
fn explorer(tables: usize, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .with_context_setup(|ctx| {
            theme::install(ctx);
            ctx.global_style_mut(|style| style.animation_time = 0.0);
        })
        .build_ui_state(
            |ui, state: &mut ExplorerState| {
                let mut tree = TreeCtx {
                    current_db: None,
                    favorites: &BTreeMap::new(),
                    recents: &BTreeMap::new(),
                    now_ms: 0,
                    schema_marks: &BTreeMap::new(),
                    confirm_writes: &BTreeMap::new(),
                    view: TreeView::Grouped,
                    row_counts: true,
                    recent: true,
                    kinds: &mut state.kinds,
                };
                let shown = state.explorer.show(ui, &mut tree);
                state.actions.extend(shown);
            },
            ExplorerState {
                explorer: Explorer::new(),
                actions: Vec::new(),
                kinds: GROUPED_KINDS,
            },
        );
    let table_items = objects("table", tables);
    settle(&mut harness, &table_items)?;
    for header in [DATABASE, SCHEMA] {
        click(&mut harness, header)?;
        settle(&mut harness, &table_items)?;
    }
    let timings = time_frames(&mut harness, frames);
    if painted(&harness)
        .iter()
        .any(|(shown, _)| shown.contains(&name("table", 0)))
    {
        Ok(timings)
    } else {
        Err("the first table is not on screen".into())
    }
}

/// One fake database thread: what the app sent it and where it answers.
struct Fake {
    commands: Receiver<Command>,
    events: Sender<Event>,
    query: Option<u64>,
    started: bool,
}

/// The fake threads the app has started, in the order it started them.
type Fakes = Rc<RefCell<Vec<Fake>>>;

/// The keychain stand-in's read: no profile has a password.
fn no_password(_: i64) -> Result<Option<String>, SecretError> {
    Ok(None)
}

/// The keychain stand-in's write: nothing is stored.
fn drop_password(_: i64, _: &str) -> Result<(), SecretError> {
    Ok(())
}

/// The keychain stand-in's delete: nothing is stored.
fn forget_password(_: i64) -> Result<(), SecretError> {
    Ok(())
}

/// The name of profile `index`.
fn link_name(index: usize) -> String {
    format!("Link {index}")
}

/// The app on an in-memory store holding `profiles` SQL Server profiles, every connection it opens on
/// a fake thread of `Fakes`. Nothing leaves the process.
fn fake_app(profiles: usize) -> Result<(Harness<'static, App>, Fakes), Box<dyn Error>> {
    let store = Store::open_in_memory()?;
    for index in 0..profiles {
        store.save_profile(&Profile {
            id: None,
            folder: String::new(),
            name: link_name(index),
            environment: Environment::Test,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "example.test".to_owned(),
                port: 14999,
                user: "sa".to_owned(),
                auth: Auth::Password,
                ..ConnConfig::default()
            },
            kind: Kind::Mssql,
            color: None,
        })?;
    }
    let fakes = Fakes::default();
    let started = Rc::clone(&fakes);
    let spawn_worker = Box::new(move || {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        started.borrow_mut().push(Fake {
            commands: sent,
            events,
            query: None,
            started: false,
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
    let keychain = Keychain {
        password: no_password,
        set_password: drop_password,
        delete_password: forget_password,
    };
    let harness = Harness::builder()
        .with_size(WINDOW)
        .with_context_setup(theme::install)
        .build_eframe(move |_| {
            App::with_spawners(
                spawn_worker,
                spawn_kv,
                spawn_es,
                spawn_pulsar,
                AiHandle { commands, events },
                Some(store),
                keychain,
            )
        });
    Ok((harness, fakes))
}

/// Answers what the app asked its fake threads. With a `chunk`, every thread that runs a query
/// also delivers that chunk of rows.
fn serve(fakes: &Fakes, chunk: Option<&ResultSet>) -> Result<(), Box<dyn Error>> {
    for fake in fakes.borrow_mut().iter_mut() {
        for command in fake.commands.try_iter() {
            match command {
                Command::Connect(_) => fake.events.send(Event::Connected {
                    server: "fake".to_owned(),
                })?,
                Command::Execute { query_id, .. } => {
                    fake.query = Some(query_id);
                    fake.started = false;
                }
                _ => {}
            }
        }
        let (Some(query_id), Some(chunk)) = (fake.query, chunk) else {
            continue;
        };
        if !fake.started {
            fake.started = true;
            fake.events.send(Event::ResultStarted {
                query_id,
                set_index: 0,
                columns: columns_meta(APP_COLUMNS),
            })?;
        }
        fake.events.send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk.clone(),
        })?;
    }
    Ok(())
}

/// Steps `harness` `frames` times, answering the fake threads before each step.
fn drive(
    harness: &mut Harness<'_, App>,
    fakes: &Fakes,
    frames: usize,
) -> Result<(), Box<dyn Error>> {
    for _ in 0..frames {
        serve(fakes, None)?;
        harness.step();
    }
    Ok(())
}

/// Clicks the widget labelled `label`, then lets the fake threads answer.
fn click_label(
    harness: &mut Harness<'_, App>,
    fakes: &Fakes,
    label: &str,
) -> Result<(), Box<dyn Error>> {
    harness
        .query_by_label(label)
        .ok_or_else(|| format!("`{label}` is not on screen"))?
        .click();
    drive(harness, fakes, 3)
}

/// Clicks into the query editor of the open tab and types `text` there.
fn type_in_editor(
    harness: &mut Harness<'_, App>,
    fakes: &Fakes,
    text: &str,
) -> Result<(), Box<dyn Error>> {
    harness
        .query_by_role(egui::accesskit::Role::MultilineTextInput)
        .ok_or("the window shows no editor")?
        .click();
    drive(harness, fakes, 2)?;
    harness.event(egui::Event::Text(text.to_owned()));
    drive(harness, fakes, 2)
}

/// Opens the connection of profile `index`, runs [`QUERY`] on it and checks that its fake thread, the last started, has it.
fn open_and_run(
    harness: &mut Harness<'_, App>,
    fakes: &Fakes,
    index: usize,
) -> Result<(), Box<dyn Error>> {
    click_label(harness, fakes, &link_name(index))?;
    type_in_editor(harness, fakes, QUERY)?;
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Enter);
    drive(harness, fakes, 3)?;
    match fakes.borrow().last() {
        Some(Fake { query: Some(_), .. }) => Ok(()),
        _ => Err(format!("connection {index} was never asked to run the query").into()),
    }
}

/// The text of the labels and values the last frame showed.
fn visible(harness: &Harness<'_, App>) -> Vec<String> {
    harness
        .root()
        .children_recursive()
        .flat_map(|node| {
            let node = node.accesskit_node();
            [node.label(), node.value()]
        })
        .flatten()
        .collect()
}

/// A chunk of `rows` rows of [`APP_COLUMNS`] short cells.
fn app_chunk(rows: usize) -> Result<ResultSet, Box<dyn Error>> {
    wide_set(rows, APP_COLUMNS)
}

/// `links` connections, each streaming a chunk of `chunk_rows` rows per frame into the whole app frame.
/// Fails when a connection never ran its query or the status line shows no rows.
fn app_stream(
    links: usize,
    chunk_rows: usize,
    frames: usize,
) -> Result<Vec<Duration>, Box<dyn Error>> {
    let (mut harness, fakes) = fake_app(links)?;
    harness.run_steps(3);
    // Bottom row first: an open connection unfolds its tree under its row and pushes the rows below it out of the window.
    for index in (0..links).rev() {
        open_and_run(&mut harness, &fakes, index)?;
    }
    let chunk = app_chunk(chunk_rows)?;
    let mut timings = Vec::with_capacity(frames);
    for _ in 0..frames {
        serve(&fakes, Some(&chunk))?;
        let started = Instant::now();
        harness.step();
        timings.push(started.elapsed());
    }
    harness.step();
    if visible(&harness)
        .iter()
        .any(|shown| shown.contains(&format!("{}", chunk_rows * frames)))
    {
        Ok(timings)
    } else {
        Err("the active tab shows none of the streamed rows".into())
    }
}

/// One connection holding a finished set of `rows` rows, drawn `frames` times while nothing happens.
/// Fails when the status line does not show the row count.
fn app_idle(rows: usize, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    let (mut harness, fakes) = fake_app(1)?;
    harness.run_steps(3);
    open_and_run(&mut harness, &fakes, 0)?;
    let chunk = app_chunk(IDLE_CHUNK_ROWS)?;
    for _ in 0..rows.div_ceil(IDLE_CHUNK_ROWS) {
        serve(&fakes, Some(&chunk))?;
        harness.step();
    }
    let query_id = fakes
        .borrow()
        .first()
        .and_then(|fake| fake.query)
        .ok_or("the connection has no query")?;
    fakes.borrow()[0].events.send(Event::QueryDone {
        query_id,
        elapsed: Duration::ZERO,
        total_rows: rows as u64,
    })?;
    drive(&mut harness, &fakes, 3)?;
    let timings = time_frames(&mut harness, frames);
    if visible(&harness)
        .iter()
        .any(|shown| shown.contains(&rows.to_string()))
    {
        Ok(timings)
    } else {
        Err("the status line does not show the loaded rows".into())
    }
}

/// An editor holding `chars` characters, one more typed per frame.
/// Fails when the editor does not hold the typed text.
fn editor_type(chars: usize, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    let (mut harness, fakes) = fake_app(0)?;
    harness.run_steps(3);
    let text = EDITOR_LINE.repeat(chars / EDITOR_LINE.len() + 1);
    type_in_editor(&mut harness, &fakes, &text[..chars])?;
    let timings = (0..frames)
        .map(|_| {
            harness.event(egui::Event::Text("x".to_owned()));
            let started = Instant::now();
            harness.step();
            started.elapsed()
        })
        .collect();
    let held: usize = harness
        .query_by_role(egui::accesskit::Role::MultilineTextInput)
        .map(|editor| {
            editor
                .children()
                .filter_map(|row| row.accesskit_node().value())
                .map(|run| run.chars().count())
                .sum()
        })
        .unwrap_or_default();
    if held >= chars + frames {
        Ok(timings)
    } else {
        Err(format!("the editor holds {held} characters, not {chars}").into())
    }
}

/// A highlighted script of `lines` lines in an editor scrolled [`SCROLL_POINTS`] per frame; a frame
/// is the layout and the tessellation, with accessibility off as in a window nobody reads aloud.
/// Fails when the last frame still shows the top: an editor that did not scroll is not the scenario.
fn editor_scroll(lines: usize, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut editor = Editor::new();
    editor.set_text(SCRIPT_LINE.repeat(lines));
    let mut offset = 0.0;
    let mut frame = |scrolling: bool| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WINDOW[0], WINDOW[1]),
            )),
            ..Default::default()
        };
        let started = Instant::now();
        let mut output = ctx.run_ui(input, |ui| {
            if scrolling {
                ui.scroll_with_delta_animation(
                    egui::vec2(0.0, -SCROLL_POINTS),
                    egui::style::ScrollAnimation::none(),
                );
            }
            let area = egui::ScrollArea::vertical().show(ui, |ui| editor.show(ui, &[]));
            offset = area.state.unclamped_offset().y;
        });
        output.textures_delta.clear();
        let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
        let elapsed = started.elapsed();
        drop(meshes);
        elapsed
    };
    frame(false);
    let timings: Vec<Duration> = (0..frames).map(|_| frame(true)).collect();
    if offset > SCROLL_POINTS {
        Ok(timings)
    } else {
        Err(format!("the editor did not scroll: offset is {offset}").into())
    }
}

/// A highlighted script of `lines` lines with one character typed per frame, so every frame lexes
/// and lays out the line it touches; a frame is the layout and the tessellation, accessibility off.
/// Fails when the script does not hold the typed characters.
fn editor_type_script(lines: usize, frames: usize) -> Result<Vec<Duration>, Box<dyn Error>> {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut editor = Editor::new();
    let script = SCRIPT_LINE.repeat(lines);
    editor.set_text(script.clone());
    let mut frame = |events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WINDOW[0], WINDOW[1]),
            )),
            events,
            ..Default::default()
        };
        let started = Instant::now();
        let mut output = ctx.run_ui(input, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| editor.show(ui, &[]));
        });
        output.textures_delta.clear();
        let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
        let elapsed = started.elapsed();
        drop(meshes);
        elapsed
    };
    frame(Vec::new());
    let click = |pressed| egui::Event::PointerButton {
        pos: SCRIPT_CLICK,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(vec![egui::Event::PointerMoved(SCRIPT_CLICK), click(true)]);
    frame(vec![click(false)]);
    let timings: Vec<Duration> = (0..frames)
        .map(|_| frame(vec![egui::Event::Text("x".to_owned())]))
        .collect();
    let typed = editor.text.len() - script.len();
    if typed == frames {
        Ok(timings)
    } else {
        Err(format!("the script took {typed} typed characters, not {frames}").into())
    }
}

/// Steps `harness` `frames` times; returns the time of each step.
fn time_frames<S>(harness: &mut Harness<'_, S>, frames: usize) -> Vec<Duration> {
    (0..frames)
        .map(|_| {
            let started = Instant::now();
            harness.step();
            started.elapsed()
        })
        .collect()
}

/// The text the last frame of `harness` painted, with where.
fn painted<S>(harness: &Harness<'_, S>) -> Vec<(String, egui::Rect)> {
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

/// Clicks the painted text `wanted`: the tree draws a kind glyph in front of the names of its rows,
/// and the scenario names a row by its name.
fn click(harness: &mut Harness<'_, ExplorerState>, wanted: &str) -> Result<(), Box<dyn Error>> {
    let rect = painted(harness)
        .into_iter()
        .find(|(shown, _)| shown == wanted || name_of(shown) == wanted)
        .map(|(_, rect)| rect)
        .ok_or_else(|| format!("`{wanted}` is not on screen"))?;
    let pos = rect.center();
    harness.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.step();
    Ok(())
}

/// Draws frames and answers what the tree asks for until a frame asks for nothing. A database
/// answers with `tables` as its whole contents; a node the tree no longer asks fails the scenario.
fn settle(
    harness: &mut Harness<'_, ExplorerState>,
    tables: &[DbObject],
) -> Result<(), Box<dyn Error>> {
    for _ in 0..10 {
        harness.step();
        let asked = std::mem::take(&mut harness.state_mut().actions);
        let mut answered = false;
        for action in asked {
            let ExplorerAction::Send(Command::Explore { request_id, node }) = action else {
                continue;
            };
            let event = match &node {
                Node::Databases => Event::Explored {
                    request_id,
                    node,
                    items: items_named(&[DATABASE]),
                },
                Node::Contents { database } => Event::Contents {
                    request_id,
                    database: database.clone(),
                    objects: tables.to_vec(),
                },
                Node::Columns { .. } => Event::Explored {
                    request_id,
                    node,
                    items: Vec::new(),
                },
                other => return Err(format!("the tree asks {other:?}").into()),
            };
            answered |= harness.state_mut().explorer.apply(&event);
        }
        if !answered {
            return Ok(());
        }
    }
    Err("the object tree keeps asking".into())
}

/// A set of `rows` × `columns` short cells, each text built from its row and column.
fn wide_set(rows: usize, columns: usize) -> Result<ResultSet, Box<dyn Error>> {
    let mut rs = ResultSet::new(columns_meta(columns));
    for row in 0..rows {
        for col in 0..columns {
            rs.push_cell(|out| {
                use std::fmt::Write as _;
                write!(out, "v{}", (row * 31 + col) % 1_000).is_ok()
            })?;
        }
    }
    Ok(rs)
}

/// `count` text columns named `c0`, `c1`, ….
fn columns_meta(count: usize) -> Vec<ColumnMeta> {
    (0..count)
        .map(|col| ColumnMeta {
            name: format!("c{col}"),
            type_name: "nvarchar".to_owned(),
        })
        .collect()
}

/// The name of item `index` under `stem`, zero-padded so names sort in index order.
fn name(stem: &str, index: usize) -> String {
    format!("{stem}{index:05}")
}

/// `count` items named by [`name`], with a type in `detail`.
fn names(stem: &str, count: usize) -> Vec<Item> {
    (0..count)
        .map(|index| Item {
            name: name(stem, index),
            detail: "string".to_owned(),
        })
        .collect()
}

/// `count` tables of one schema named by `name(stem, index)`.
fn objects(stem: &str, count: usize) -> Vec<DbObject> {
    (0..count)
        .map(|index| DbObject {
            schema: SCHEMA.to_owned(),
            name: name(stem, index),
            kind: ObjectKind::Table,
            rows: Some(index as u64),
        })
        .collect()
}

/// Items with exactly these names and nothing in `detail`.
fn items_named(labels: &[&str]) -> Vec<Item> {
    labels
        .iter()
        .map(|label| Item {
            name: (*label).to_owned(),
            detail: String::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // a scroll that never reaches the grid times a grid at the top, and the scenario would pass with
    // cheap frames; the scenario fails on it, so a green run proves the rows moved.
    #[test]
    fn the_wide_grid_scenario_scrolls_down() {
        let timings = grid_wide_scroll(5_000, 6, 10).unwrap();
        assert_eq!(timings.len(), 10);
    }

    // a sideways scroll that never reaches the grid times the leftmost columns only, the cheap case.
    #[test]
    fn the_wide_grid_scenario_scrolls_right() {
        let timings = grid_wide_hscroll(50, 200, 10).unwrap();
        assert_eq!(timings.len(), 10);
    }

    // an expand sequence that stops a branch short draws "loading…" and times an empty tree.
    #[test]
    fn the_object_tree_scenario_opens_down_to_the_tables() {
        let timings = explorer(50, 3).unwrap();
        assert_eq!(timings.len(), 3);
    }

    // a scan answer the tree rejects (wrong id or prefix) leaves the tree on "loading…".
    #[test]
    fn the_key_tree_scenario_shows_the_scanned_keys() {
        let timings = key_tree(50, 3).unwrap();
        assert_eq!(timings.len(), 3);
    }

    // a cell text shorter than asked makes the big-cell budget meaningless.
    #[test]
    fn the_big_cells_scenario_draws_cells_of_the_asked_size() {
        let timings = grid_big_cells(3, 2, 5_000, 2).unwrap();
        assert_eq!(timings.len(), 2);
    }

    // the card's acceptance data: a typo in a size, frame count or budget passes every other test.
    #[test]
    fn the_scenarios_have_the_sizes_frames_and_budgets_of_the_card() {
        let table: Vec<_> = SCENARIOS
            .iter()
            .map(|s| (s.name, s.n, s.frames, s.budget_ms))
            .collect();
        assert_eq!(
            table,
            [
                ("grid_wide_scroll", 100_000, 60, 8.0),
                ("grid_wide_hscroll", 100_000, 60, 8.0),
                ("grid_big_cells", 50, 30, 16.0),
                ("key_tree_10k", 10_000, 30, 4.0),
                ("explorer_10k", 10_000, 30, 4.0),
                ("app_stream_5_links", 10_000, 60, 16.0),
                ("app_idle_1m", 1_000_000, 60, 16.0),
                ("editor_type_5k", 5_000, 60, 16.0),
                ("editor_scroll_50k", 50_000, 60, 16.0),
                ("editor_type_50k", 50_000, 60, 16.0),
            ]
        );
        assert_eq!(
            (WIDE_COLUMNS, BIG_COLUMNS, BIG_CELL_BYTES),
            (200, 4, 1_000_000)
        );
    }

    // a connection that never runs its query streams nothing, and the frame times are those of an idle app.
    #[test]
    fn the_stream_scenario_streams_into_every_connection() {
        let timings = app_stream(3, 50, 4).unwrap();
        assert_eq!(timings.len(), 4);
    }

    // a set that never finishes loading leaves the idle frame a loading frame, not an idle one.
    #[test]
    fn the_idle_scenario_holds_the_whole_set() {
        let timings = app_idle(20_000, 3).unwrap();
        assert_eq!(timings.len(), 3);
    }

    // a keystroke that misses the editor times an app that nobody types into.
    #[test]
    fn the_editor_scenario_types_into_the_editor() {
        let timings = editor_type(300, 3).unwrap();
        assert_eq!(timings.len(), 3);
    }

    // an editor that does not scroll times a script at the top, and the scenario would pass with cheap frames.
    #[test]
    fn the_editor_scroll_scenario_scrolls_down() {
        let timings = editor_scroll(500, 3).unwrap();
        assert_eq!(timings.len(), 3);
    }

    // a keystroke that misses the editor times a script that is lexed and laid out once, not per edit.
    #[test]
    fn the_editor_type_script_scenario_types_into_the_script() {
        let timings = editor_type_script(500, 3).unwrap();
        assert_eq!(timings.len(), 3);
    }

    // a scenario that times an empty tree must fail, not report fast frames.
    #[test]
    fn a_scenario_whose_content_never_shows_fails() {
        assert!(key_tree(0, 2).is_err());
    }

    // env values: garbage or zero frames and an unknown scenario must be refused, not ignored.
    #[test]
    fn env_values_are_validated() {
        assert_eq!(parse_frames(None), Ok(None));
        assert_eq!(parse_frames(Some("7")), Ok(Some(7)));
        assert!(parse_frames(Some("0")).is_err());
        assert!(parse_frames(Some("x")).is_err());
        assert!(check_only(None).is_ok());
        assert!(check_only(Some("key_tree_10k")).is_ok());
        assert!(check_only(Some("nope")).is_err());
    }

    // the budgets are p95 budgets: a median-based `over` hides the slow frames this suite is for.
    #[test]
    fn over_means_the_p95_is_strictly_above_budget() {
        let scenario = &SCENARIOS[2];
        let stats = |p95_ms| Stats {
            median_ms: 0.0,
            p95_ms,
            max_ms: 0.0,
        };
        assert!(!is_over(&stats(scenario.budget_ms), scenario));
        assert!(is_over(&stats(scenario.budget_ms + 0.5), scenario));
    }

    // an off-by-one rank reads the max as p95 at the 30 and 60 frame counts.
    #[test]
    fn p95_is_the_nearest_rank() {
        let ms = |count: u64| summarize((1..=count).map(Duration::from_millis).collect());
        assert_eq!(ms(30).p95_ms, 29.0);
        assert_eq!(ms(60).p95_ms, 57.0);
        assert_eq!(ms(30).median_ms, 15.5);
    }

    // the PERF_OUT consumers read these seven keys; a renamed key or a string `over` breaks them.
    #[test]
    fn the_json_line_has_the_seven_keys() {
        let stats = Stats {
            median_ms: 1.23456,
            p95_ms: 2.0,
            max_ms: 3.0,
        };
        let line = json_line(&SCENARIOS[0], &stats, true);
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        let object = value.as_object().unwrap();
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "budget_ms",
                "max_ms",
                "median_ms",
                "n",
                "over",
                "p95_ms",
                "scenario"
            ]
        );
        assert_eq!(object["median_ms"], 1.23);
        assert_eq!(object["over"], true);
    }
}
