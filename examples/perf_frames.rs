//! Performance suite for the widgets that scale with data: the result grid, the key tree and the object tree.
//!
//! `cargo run --release --example perf_frames`. It reports and never gates: a scenario whose p95 frame
//! time is over its budget is marked `over`, the exit code stays 0. `PERF_RUNS` sets the frames per
//! scenario, `PERF_ONLY=<name>` runs one scenario, `PERF_OUT=<file>` also appends the JSON lines to that
//! file. A frame is one `Harness::step`; no GPU renders it.

use std::collections::BTreeMap;
use std::env;
use std::error::Error;
use std::fs::OpenOptions;
use std::io::Write;
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use mssql_ui::db::catalog::{Item, Node, ObjectKind};
use mssql_ui::db::protocol::{Command, Event};
use mssql_ui::kv::protocol::KvCommand;
use mssql_ui::model::result::{ColumnMeta, ResultSet};
use mssql_ui::ui::explorer::{Explorer, ExplorerAction};
use mssql_ui::ui::grid::{GridView, column_widths, show_grid};
use mssql_ui::ui::key_tree::{KeyTree, KeyTreeAction};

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
const BRANCH: &str = "Tables";
/// Text a big cell repeats.
const FILLER: &str = "lorem ipsum dolor sit amet ";

/// One scenario: its name, the rows or keys it draws, its frames and its p95 budget in milliseconds.
struct Scenario {
    name: &'static str,
    n: usize,
    frames: usize,
    budget_ms: f64,
}

/// Every scenario, in run order.
const SCENARIOS: [Scenario; 5] = [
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

/// What the object tree harness keeps between frames: the tree and what its last frames asked for.
struct ExplorerState {
    explorer: Explorer,
    actions: Vec<ExplorerAction>,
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
    let mut widths = column_widths(&rs, SAMPLE_ROWS, CHAR_WIDTH, MIN_WIDTH, MAX_WIDTH);
    let view = GridView::default();
    let mut harness = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, scrolling: &mut bool| {
            if *scrolling {
                ui.scroll_with_delta_animation(
                    egui::vec2(0.0, -SCROLL_POINTS),
                    egui::style::ScrollAnimation::none(),
                );
            }
            show_grid(ui, &rs, &mut widths, None, &view);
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
    let mut widths = column_widths(&rs, SAMPLE_ROWS, CHAR_WIDTH, MIN_WIDTH, MAX_WIDTH);
    let view = GridView::default();
    let mut harness = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, scrolling: &mut bool| {
            if *scrolling {
                ui.scroll_with_delta_animation(
                    egui::vec2(-SCROLL_POINTS, 0.0),
                    egui::style::ScrollAnimation::none(),
                );
            }
            show_grid(ui, &rs, &mut widths, None, &view);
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
    let mut widths = column_widths(&rs, SAMPLE_ROWS, CHAR_WIDTH, MIN_WIDTH, MAX_WIDTH);
    let view = GridView::default();
    let mut harness = Harness::builder().with_size(WINDOW).build_ui(|ui| {
        show_grid(ui, &rs, &mut widths, None, &view);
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
        .with_context_setup(|ctx| ctx.global_style_mut(|style| style.animation_time = 0.0))
        .build_ui_state(
            |ui, state: &mut ExplorerState| {
                let shown = state
                    .explorer
                    .show(ui, None, &BTreeMap::new(), &BTreeMap::new());
                state.actions.extend(shown);
            },
            ExplorerState {
                explorer: Explorer::new(),
                actions: Vec::new(),
            },
        );
    let table_items = names("table", tables);
    settle(&mut harness, &table_items)?;
    for header in [DATABASE, SCHEMA, BRANCH] {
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

/// Clicks the painted text `wanted`.
fn click(harness: &mut Harness<'_, ExplorerState>, wanted: &str) -> Result<(), Box<dyn Error>> {
    let rect = painted(harness)
        .into_iter()
        .find(|(shown, _)| shown == wanted)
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

/// Draws frames and answers what the tree asks for until a frame asks for nothing.
fn settle(
    harness: &mut Harness<'_, ExplorerState>,
    table_items: &[Item],
) -> Result<(), Box<dyn Error>> {
    for _ in 0..10 {
        harness.step();
        let asked = std::mem::take(&mut harness.state_mut().actions);
        let mut answered = false;
        for action in asked {
            let ExplorerAction::Send(Command::Explore { request_id, node }) = action else {
                continue;
            };
            let items = match &node {
                Node::Databases => items_named(&[DATABASE]),
                Node::Schemas { .. } => items_named(&[SCHEMA]),
                Node::Objects {
                    kind: ObjectKind::Table,
                    ..
                } => table_items.to_vec(),
                Node::Objects { .. } | Node::Columns { .. } => Vec::new(),
            };
            let event = Event::Explored {
                request_id,
                node,
                items,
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
            ]
        );
        assert_eq!(
            (WIDE_COLUMNS, BIG_COLUMNS, BIG_CELL_BYTES),
            (200, 4, 1_000_000)
        );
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
