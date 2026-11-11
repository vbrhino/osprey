//! Performance suite for the data paths that scale with result size: ingest, sort, export, clone, KV shaping.
//!
//! `cargo run --release --example perf_core`. It reports and never gates: a scenario over budget is marked
//! `over`, the exit code stays 0. `PERF_RUNS` sets the runs per scenario (default 5, 3 for the 1M ones),
//! `PERF_ONLY=<name>` runs one scenario, `PERF_OUT=<file>` also appends the JSON lines to that file.

use std::borrow::Cow;
use std::env;
use std::error::Error;
use std::fs::OpenOptions;
use std::hint::black_box;
use std::io::Write;
use std::time::{Duration, Instant};

use mssql_ui::db::protocol::Batcher;
use mssql_ui::kv::reply::shape;
use mssql_ui::model::cell::write_cell;
use mssql_ui::model::export::{Format, export};
use mssql_ui::model::result::{ColumnMeta, ResultSet};
use mssql_ui::model::sort::{ValueKind, sort_order};
use redis::Value;
use tiberius::ColumnData;

/// Rows of the big set.
const ROWS: usize = 1_000_000;
/// Columns per row: five `int` and five `nvarchar` cells.
const COLUMNS: usize = 10;
/// Rows after which a chunk ships.
const MAX_ROWS: usize = 2_000;
/// Age of a chunk's first row after which an incomplete chunk ships.
const MAX_AGE: Duration = Duration::from_millis(50);
/// Elements of the KV reply.
const KV_ITEMS: usize = 100_000;
/// Seed of the data generator.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// Distinct words in the string columns.
const WORD_COUNT: usize = 64;
/// Runs of a 1M scenario when `PERF_RUNS` is not set.
const BIG_RUNS: usize = 3;
/// Runs of a small scenario when `PERF_RUNS` is not set.
const SMALL_RUNS: usize = 5;
/// Syllables the words are built from: mixed case, accents and non-ASCII letters.
const SYLLABLES: [&str; 12] = [
    "al", "Ben", "ço", "Dé", "éa", "Ål", "ze", "Öst", "ñu", "ßa", "ÉC", "ki",
];
/// Name and server type of each column.
const SCHEMA: [(&str, &str); COLUMNS] = [
    ("id", "int"),
    ("aantal", "int"),
    ("prijs", "int"),
    ("code", "int"),
    ("positie", "int"),
    ("naam", "nvarchar"),
    ("stad", "nvarchar"),
    ("gemeente", "nvarchar"),
    ("land", "nvarchar"),
    ("status", "nvarchar"),
];
/// Column the number sort uses.
const NUMBER_COL: usize = 0;
/// Column the text sort uses.
const TEXT_COL: usize = 5;

/// One scenario: its name, the rows it handles and its budget in milliseconds.
struct Scenario {
    name: &'static str,
    n: usize,
    budget_ms: f64,
    big: bool,
}

/// Every scenario, in run order; `ingest_1m` first, because it builds the set the others reuse.
const SCENARIOS: [Scenario; 6] = [
    Scenario {
        name: "ingest_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
    },
    Scenario {
        name: "sort_number_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
    },
    Scenario {
        name: "sort_text_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
    },
    Scenario {
        name: "export_csv_1m",
        n: ROWS,
        budget_ms: 1_500.0,
        big: true,
    },
    Scenario {
        name: "clone_set_1m",
        n: ROWS,
        budget_ms: 2.0,
        big: true,
    },
    Scenario {
        name: "kv_shape_100k",
        n: KV_ITEMS,
        budget_ms: 100.0,
        big: false,
    },
];

/// Timings of one scenario, in milliseconds.
struct Stats {
    median_ms: f64,
    p95_ms: f64,
    max_ms: f64,
}

/// Runs the selected scenarios, printing a JSON line per scenario to stdout and a table to stderr.
fn main() -> Result<(), Box<dyn Error>> {
    let only = env::var("PERF_ONLY").ok();
    if let Some(name) = &only
        && !SCENARIOS.iter().any(|scenario| scenario.name == name)
    {
        return Err(format!("PERF_ONLY: unknown scenario `{name}`").into());
    }
    let runs_override = env::var("PERF_RUNS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|runs| *runs > 0);
    let mut out = match env::var("PERF_OUT") {
        Ok(path) => Some(OpenOptions::new().create(true).append(true).open(path)?),
        Err(_) => None,
    };

    eprintln!(
        "{:<16} {:>9} {:>4} {:>10} {:>10} {:>10} {:>10}  over",
        "scenario", "n", "runs", "median_ms", "p95_ms", "max_ms", "budget_ms"
    );
    let mut set: Option<ResultSet> = None;
    for scenario in &SCENARIOS {
        if only.as_deref().is_some_and(|name| name != scenario.name) {
            continue;
        }
        let runs = runs_override.unwrap_or(if scenario.big { BIG_RUNS } else { SMALL_RUNS });
        let stats = run(scenario, runs, &mut set)?;
        let over = stats.median_ms > scenario.budget_ms;
        let line = json_line(scenario, &stats, over);
        println!("{line}");
        if let Some(file) = out.as_mut() {
            writeln!(file, "{line}")?;
        }
        eprintln!(
            "{:<16} {:>9} {:>4} {:>10.1} {:>10.1} {:>10.1} {:>10.1}  {}",
            scenario.name,
            scenario.n,
            runs,
            stats.median_ms,
            stats.p95_ms,
            stats.max_ms,
            scenario.budget_ms,
            if over { "OVER" } else { "ok" }
        );
    }
    Ok(())
}

/// Times `scenario` over `runs` runs; the 1M set is built once into `set` and reused by later scenarios.
fn run(
    scenario: &Scenario,
    runs: usize,
    set: &mut Option<ResultSet>,
) -> Result<Stats, Box<dyn Error>> {
    if scenario.name == "ingest_1m" {
        let (timings, built) = measure(runs, || Ok(ingest(ROWS)?))?;
        *set = Some(built);
        return Ok(summarize(timings));
    }
    if scenario.name == "kv_shape_100k" {
        let args: Vec<String> = ["LRANGE", "queue", "0", "-1"].map(String::from).to_vec();
        let reply = Value::Array(
            (0..KV_ITEMS)
                .map(|index| Value::BulkString(format!("item-{index}").into_bytes()))
                .collect(),
        );
        let (timings, _) = measure(runs, || Ok(shape(&args, &reply)))?;
        return Ok(summarize(timings));
    }
    if set.is_none() {
        *set = Some(ingest(ROWS)?);
    }
    let rs = set.as_ref().ok_or("the 1M set is not built")?;
    let timings = match scenario.name {
        "sort_number_1m" => {
            measure(runs, || {
                Ok(sort_order(rs, NUMBER_COL, ValueKind::Number, false))
            })?
            .0
        }
        "sort_text_1m" => {
            measure(runs, || {
                Ok(sort_order(rs, TEXT_COL, ValueKind::Text, false))
            })?
            .0
        }
        "export_csv_1m" => {
            measure(runs, || {
                let mut out = Vec::new();
                export(rs, None, None, Format::Csv, "", &mut out)?;
                Ok(out)
            })?
            .0
        }
        "clone_set_1m" => measure(runs, || Ok(rs.clone()))?.0,
        other => return Err(format!("no runner for scenario `{other}`").into()),
    };
    Ok(summarize(timings))
}

/// Runs `work` `runs` times, timing each run apart from dropping its result; returns the timings and the last result.
fn measure<T>(
    runs: usize,
    mut work: impl FnMut() -> Result<T, Box<dyn Error>>,
) -> Result<(Vec<Duration>, T), Box<dyn Error>> {
    let mut timings = Vec::with_capacity(runs);
    let mut last = None;
    for _ in 0..runs {
        let started = Instant::now();
        let value = black_box(work()?);
        timings.push(started.elapsed());
        last = Some(value);
    }
    Ok((timings, last.ok_or("a scenario needs at least one run")?))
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

/// Streams `rows` generated rows the way the worker does: cells into a [`Batcher`], chunks appended to one set.
fn ingest(rows: usize) -> Result<ResultSet, mssql_ui::model::result::CapacityError> {
    let words = words();
    let mut state = SEED;
    let mut batch = Batcher::new(columns(), MAX_ROWS, MAX_AGE);
    let mut set = ResultSet::new(columns());
    for _ in 0..rows {
        for data in row(&mut state, &words) {
            batch.current().push_cell(|text| write_cell(&data, text))?;
        }
        if let Some(chunk) = batch.row_done(Instant::now()) {
            set.append(chunk)?;
        }
    }
    if let Some(chunk) = batch.flush() {
        set.append(chunk)?;
    }
    Ok(set)
}

/// The next value of the xorshift64 generator.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// One generated row: five random ints and five words.
fn row<'a>(state: &mut u64, words: &'a [String]) -> [ColumnData<'a>; COLUMNS] {
    let mut int = || ColumnData::I32(Some((next(state) >> 32) as i32 % 1_000_000));
    let word = |draw: u64| {
        ColumnData::String(Some(Cow::Borrowed(
            words[draw as usize % words.len()].as_str(),
        )))
    };
    let ints = [int(), int(), int(), int(), int()];
    let draws = [
        next(state),
        next(state),
        next(state),
        next(state),
        next(state),
    ];
    let [a, b, c, d, e] = ints;
    [
        a,
        b,
        c,
        d,
        e,
        word(draws[0]),
        word(draws[1]),
        word(draws[2]),
        word(draws[3]),
        word(draws[4]),
    ]
}

/// [`WORD_COUNT`] distinct words of two or three syllables, mixed case and non-ASCII.
fn words() -> Vec<String> {
    let count = SYLLABLES.len();
    (0..WORD_COUNT)
        .map(|index| {
            let mut word = format!(
                "{}{}",
                SYLLABLES[index % count],
                SYLLABLES[(index * 5 + 3) % count]
            );
            if index % 3 == 0 {
                word.push_str(SYLLABLES[(index * 7 + 1) % count]);
            }
            word
        })
        .collect()
}

/// The columns of the set.
fn columns() -> Vec<ColumnMeta> {
    SCHEMA
        .iter()
        .map(|(name, type_name)| ColumnMeta {
            name: (*name).to_owned(),
            type_name: (*type_name).to_owned(),
        })
        .collect()
}
