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
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use mssql_ui::db::catalog::{CatalogObject, Item, ObjectKind};
use mssql_ui::db::protocol::Batcher;
use mssql_ui::kv::reply::shape;
use mssql_ui::model::cell::write_cell;
use mssql_ui::model::export::{Format, export};
use mssql_ui::model::filter::filter_rows;
use mssql_ui::model::result::{ColumnMeta, ResultSet};
use mssql_ui::model::sort::{ValueKind, sort_order};
use mssql_ui::ui::complete::complete;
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
/// Objects of the completion catalog.
const CATALOG_OBJECTS: usize = 20_000;
/// Columns per catalog object.
const CATALOG_COLUMNS: usize = 12;
/// Candidates the completion scenario asks for.
const COMPLETE_LIMIT: usize = 50;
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
/// Text the filter scenario looks for: a word part with a non-ASCII letter, so the slow path runs.
const FILTER_NEEDLE: &str = "éa";
/// Column the text sort uses.
const TEXT_COL: usize = 5;

/// One scenario: its name, the rows it handles, its budget in milliseconds and the statistic held to it.
struct Scenario {
    name: &'static str,
    n: usize,
    budget_ms: f64,
    big: bool,
    gate_p95: bool,
}

/// Every scenario, in run order; `ingest_1m` first, because it builds the set the others reuse.
const SCENARIOS: [Scenario; 8] = [
    Scenario {
        name: "ingest_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
        gate_p95: false,
    },
    Scenario {
        name: "sort_number_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
        gate_p95: false,
    },
    Scenario {
        name: "sort_text_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
        gate_p95: false,
    },
    Scenario {
        name: "filter_text_1m",
        n: ROWS,
        budget_ms: 1_000.0,
        big: true,
        gate_p95: false,
    },
    Scenario {
        name: "export_csv_1m",
        n: ROWS,
        budget_ms: 1_500.0,
        big: true,
        gate_p95: false,
    },
    Scenario {
        name: "clone_set_1m",
        n: ROWS,
        budget_ms: 0.01,
        big: true,
        gate_p95: false,
    },
    Scenario {
        name: "kv_shape_100k",
        n: KV_ITEMS,
        budget_ms: 100.0,
        big: false,
        gate_p95: false,
    },
    Scenario {
        name: "complete_20k",
        n: CATALOG_OBJECTS,
        budget_ms: 1.5,
        big: false,
        gate_p95: true,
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
    let runs_override = match env::var("PERF_RUNS") {
        Ok(value) => match value.parse::<usize>() {
            Ok(runs) if runs > 0 => Some(runs),
            _ => return Err(format!("PERF_RUNS: `{value}` is not a positive number").into()),
        },
        Err(_) => None,
    };
    let mut out = match env::var("PERF_OUT") {
        Ok(path) => Some(OpenOptions::new().create(true).append(true).open(path)?),
        Err(_) => None,
    };

    eprintln!(
        "{:<16} {:>9} {:>4} {:>10} {:>10} {:>10} {:>10}  over",
        "scenario", "n", "runs", "median_ms", "p95_ms", "max_ms", "budget_ms"
    );
    let mut set: Option<Arc<ResultSet>> = None;
    for scenario in &SCENARIOS {
        if only.as_deref().is_some_and(|name| name != scenario.name) {
            continue;
        }
        let runs = runs_for(scenario, runs_override);
        let stats = run(scenario, runs, &mut set)?;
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

/// Runs of `scenario`: the `PERF_RUNS` override, else the default for its size.
fn runs_for(scenario: &Scenario, runs_override: Option<usize>) -> usize {
    runs_override.unwrap_or(if scenario.big { BIG_RUNS } else { SMALL_RUNS })
}

/// Whether the gated statistic of `stats` (p95 or median) exceeds the budget of `scenario`.
fn is_over(stats: &Stats, scenario: &Scenario) -> bool {
    let gated = if scenario.gate_p95 {
        stats.p95_ms
    } else {
        stats.median_ms
    };
    gated > scenario.budget_ms
}

/// Times `scenario` over `runs` runs; the 1M set is built once into `set` and reused by later scenarios.
fn run(
    scenario: &Scenario,
    runs: usize,
    set: &mut Option<Arc<ResultSet>>,
) -> Result<Stats, Box<dyn Error>> {
    if scenario.name == "ingest_1m" {
        let (timings, built) = measure(runs, || Ok(ingest(ROWS)?))?;
        *set = Some(Arc::new(built));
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
    if scenario.name == "complete_20k" {
        return complete_20k(runs);
    }
    if set.is_none() {
        *set = Some(Arc::new(ingest(ROWS)?));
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
        "filter_text_1m" => {
            let never = AtomicBool::new(false);
            let (timings, kept) =
                measure(runs, || Ok(filter_rows(rs, None, FILTER_NEEDLE, &never)))?;
            if kept.is_empty() || kept.len() == ROWS {
                return Err(format!(
                    "the filter scenario keeps {} of {ROWS} rows: it measures nothing",
                    kept.len()
                )
                .into());
            }
            timings
        }
        "export_csv_1m" => {
            measure(runs, || {
                let mut out = Vec::new();
                export(rs, None, None, Format::Csv, "", &mut out)?;
                Ok(out)
            })?
            .0
        }
        "clone_set_1m" => measure(runs, || Ok(Arc::clone(rs)))?.0,
        other => return Err(format!("no runner for scenario `{other}`").into()),
    };
    Ok(summarize(timings))
}

/// Completion over a 20 000-object catalog: a keyword tail, a table tail and a column tail, each timed per call.
fn complete_20k(runs: usize) -> Result<Stats, Box<dyn Error>> {
    let columns: Vec<Item> = (0..CATALOG_COLUMNS)
        .map(|i| Item {
            name: format!("col_{i}"),
            detail: "int".into(),
        })
        .collect();
    let catalog: Vec<CatalogObject> = (0..CATALOG_OBJECTS)
        .map(|i| CatalogObject {
            schema: format!("s{}", i % 8),
            name: format!("Obj_{i}"),
            kind: ObjectKind::Table,
            columns: columns.clone(),
        })
        .collect();
    let tails = [
        ("SEL", "SELECT"),
        ("SELECT * FROM obj", "s0.Obj_0"),
        ("SELECT * FROM Obj_7 o WHERE o.col", "col_0"),
    ];
    let mut timings = Vec::with_capacity(runs * tails.len());
    for (tail, first) in tails {
        let cursor = tail.chars().count();
        for _ in 0..runs {
            let started = Instant::now();
            let (_, got) = black_box(complete(tail, cursor, &catalog, COMPLETE_LIMIT));
            timings.push(started.elapsed());
            if got.first().map(|c| c.label.as_str()) != Some(first) {
                return Err(format!("completion of `{tail}` does not start at `{first}`").into());
            }
        }
    }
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
/// Row generation is part of the timed work.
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

/// [`WORD_COUNT`] distinct words of two syllables, mixed case and non-ASCII.
fn words() -> Vec<String> {
    let count = SYLLABLES.len();
    (0..WORD_COUNT)
        .map(|index| {
            format!(
                "{}{}",
                SYLLABLES[index % count],
                SYLLABLES[(index / count + 3) % count]
            )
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

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(set: &ResultSet) -> Vec<Option<String>> {
        (0..set.row_count() * COLUMNS)
            .map(|at| set.cell(at / COLUMNS, at % COLUMNS).map(str::to_owned))
            .collect()
    }

    // dropping the closing flush loses the last partial chunk, so every scenario times a smaller set
    // than its name says.
    #[test]
    fn ingest_keeps_the_rows_of_the_last_partial_chunk() {
        let set = ingest(MAX_ROWS + 5).unwrap();
        assert_eq!(set.row_count(), MAX_ROWS + 5);
    }

    // values out of step with SCHEMA put words in the number column; an unseeded generator makes two
    // runs measure different data.
    #[test]
    fn a_row_is_five_numbers_then_five_words_and_the_same_every_run() {
        let set = ingest(1).unwrap();
        for col in 0..5 {
            assert!(set.cell(0, col).unwrap().parse::<i32>().is_ok());
        }
        for col in 5..COLUMNS {
            assert!(!set.cell(0, col).unwrap().is_empty());
        }
        assert_eq!(cells(&set), cells(&ingest(1).unwrap()));
    }

    // colliding index formulas shrink the vocabulary, and a vocabulary without uppercase or non-ASCII
    // words turns sort_text_1m into a cheap byte sort.
    #[test]
    fn words_are_distinct_mixed_case_and_non_ascii() {
        let words = words();
        let distinct: std::collections::HashSet<_> = words.iter().collect();
        assert_eq!(distinct.len(), WORD_COUNT);
        assert!(words.iter().any(|word| !word.is_ascii()));
        assert!(
            words
                .iter()
                .any(|word| word.starts_with(char::is_uppercase))
        );
        assert!(
            words
                .iter()
                .any(|word| word.starts_with(char::is_lowercase))
        );
    }

    // an off-by-one rank reads the max as the median, or the median as p95, at the default run counts.
    #[test]
    fn summary_of_one_two_three_and_five_runs() {
        let ms =
            |values: &[u64]| summarize(values.iter().copied().map(Duration::from_millis).collect());
        let one = ms(&[7]);
        assert_eq!((one.median_ms, one.p95_ms, one.max_ms), (7.0, 7.0, 7.0));
        let two = ms(&[10, 2]);
        assert_eq!((two.median_ms, two.p95_ms, two.max_ms), (6.0, 10.0, 10.0));
        let three = ms(&[9, 1, 5]);
        assert_eq!(
            (three.median_ms, three.p95_ms, three.max_ms),
            (5.0, 9.0, 9.0)
        );
        let five = ms(&[50, 10, 40, 20, 30]);
        assert_eq!(
            (five.median_ms, five.p95_ms, five.max_ms),
            (30.0, 50.0, 50.0)
        );
    }

    // the PERF_OUT consumers read these seven keys; a renamed key or a string `over` breaks them.
    #[test]
    fn the_json_line_has_the_seven_keys_and_rounds_to_two_decimals() {
        let stats = Stats {
            median_ms: 1.23456,
            p95_ms: 2.0,
            max_ms: 3.0,
        };
        let line = json_line(&SCENARIOS[6], &stats, true);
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

    // the override must beat the size default, and a median equal to the budget is not over it.
    #[test]
    fn runs_follow_the_override_and_over_means_strictly_above_budget() {
        assert_eq!(runs_for(&SCENARIOS[0], None), BIG_RUNS);
        assert_eq!(runs_for(&SCENARIOS[6], None), SMALL_RUNS);
        assert_eq!(runs_for(&SCENARIOS[0], Some(2)), 2);
        let at_budget = Stats {
            median_ms: 100.0,
            p95_ms: 0.0,
            max_ms: 0.0,
        };
        assert!(!is_over(&at_budget, &SCENARIOS[6]));
        let above = Stats {
            median_ms: 100.5,
            p95_ms: 0.0,
            max_ms: 0.0,
        };
        assert!(is_over(&above, &SCENARIOS[6]));
    }

    // a p95 regression with a healthy median slips through when `complete_20k` is gated on the median.
    #[test]
    fn complete_20k_is_gated_on_p95() {
        let scenario = &SCENARIOS[7];
        assert_eq!(scenario.name, "complete_20k");
        let slow_tail = Stats {
            median_ms: 0.5,
            p95_ms: 1.6,
            max_ms: 2.0,
        };
        assert!(is_over(&slow_tail, scenario));
        let fast_tail = Stats {
            median_ms: 1.4,
            p95_ms: 1.5,
            max_ms: 3.0,
        };
        assert!(!is_over(&fast_tail, scenario));
    }
}
