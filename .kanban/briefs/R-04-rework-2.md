# R-04 — Performance suite: core scenarios

You implement card R-04 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-04-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
A release-mode performance suite for the core data paths, run with
`cargo run --release --example perf_core`. It reports; it does not gate.

## Constraints
- Reuse the public APIs: `mssql_ui::db::protocol::Batcher`, `model::cell::write_cell`, `model::result::ResultSet`,
  `model::sort::{sort_order, ValueKind}`, `model::export::export`, `kv::reply::shape`. Mirror the set-up of
  `examples/bench_ingest.rs` (read it first).
- Timing with `std::time::Instant`; median and p95 over the runs; keep the built 1M set and reuse it across
  scenarios (build once).
- Examples default to `test = false`; this one needs no `[[example]]` entry (no tests in it).

## Pointers
`examples/bench_ingest.rs`, `src/model/sort.rs`, `src/model/export.rs`, `src/kv/reply.rs`.

## Boundaries
Only `examples/perf_core.rs`.

## Acceptance criteria
- [ ] scenarios, each with its budget: `ingest_1m` (1 000 000 × 10 through `Batcher` + `ResultSet::append`, as `examples/bench_ingest.rs`) ≤ 1000 ms; `sort_number_1m` ≤ 1000 ms; `sort_text_1m` (mixed case and non-ASCII words) ≤ 1000 ms; `export_csv_1m` (1 000 000 × 10 to a `Vec<u8>`) ≤ 1500 ms; `clone_set_1m` (`ResultSet::clone` of the 1M × 10 set — what sort, export and pin do on the UI thread today) ≤ 2 ms; `kv_shape_100k` (`kv::reply::shape` of a 100 000-element array reply) ≤ 100 ms
- [ ] each scenario runs `PERF_RUNS` times (default 5; 3 for the 1M ones), prints one JSON line `{"scenario","n","median_ms","p95_ms","max_ms","budget_ms","over"}` to stdout and a table to stderr; `PERF_OUT=<file>` also appends the JSON lines there; `PERF_ONLY=<name>` runs one scenario
- [ ] the program never fails on a budget (exit 0); it marks `over: true`
- [ ] data is built deterministically (fixed seed, no new dependency); `cargo run --release --example perf_core` finishes in under 2 minutes on this machine (report the table in the card report)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# R-04 review — test-coverage, round 1

`git diff build...HEAD`: one file, `examples/perf_core.rs`. `cargo clippy --all-targets -D warnings` clean. `cargo test --examples` runs 0 tests for perf_core. The sibling `examples/bench_ingest.rs:98` has a `#[cfg(test)]` module (flush of the last partial chunk, column/value alignment), so this repo does test example helpers. The card says "no asserts inside cargo test" (no budget gating). It does not forbid correctness tests of the harness.

Findings:

1. examples/perf_core.rs:259 `ingest` — no test. Plausible bugs: the closing `batch.flush()` is dropped, or `row_done` chunks are lost, so the "1M" set holds fewer rows. Every downstream scenario (sort, export, clone) would then be timed on the wrong size and still pass silently. bench_ingest tests exactly this (`ingest_keeps_the_rows_of_the_last_partial_chunk`). Add: `ingest(MAX_ROWS + 5)` → `row_count() == MAX_ROWS + 5`.

2. examples/perf_core.rs:228 `summarize` — no test. It carries the nontrivial math behind the AC fields `median_ms`/`p95_ms`/`max_ms`: even/odd median, nearest-rank p95 via `ceil` and `clamp`, off-by-one at 1, 2, 3 and 5 runs (the defaults). A wrong index (e.g. `last / 2 + 1`) reports a wrong median and nothing notices. Add table tests: 1 run, 2 runs, 3 runs, 5 runs with unsorted input. Assert median, p95 (5 runs → rank 5 → max), max.

3. examples/perf_core.rs:247 `json_line` — no test. The AC fixes the exact key set `{"scenario","n","median_ms","p95_ms","max_ms","budget_ms","over"}`; a renamed or dropped key breaks the consumers of `PERF_OUT` (later regression comparisons). Add: parse the line and assert the 7 keys, `over` boolean, 2-decimal rounding.

4. examples/perf_core.rs:331 `words()` + `SYLLABLES` — no test that the 64 words are distinct and that the set has mixed case and non-ASCII. The AC demands `sort_text_1m` on "mixed case and non-ASCII words". If the index formulas collapse to few distinct words (`index % 12` and `(index*5+3) % 12` can collide), or the non-ASCII/uppercase content drops out, the text sort degenerates into a trivially cheap benchmark and still reports "ok". Add: `words()` has `WORD_COUNT` distinct entries, at least one non-ASCII and one uppercase-initial word.

5. examples/perf_core.rs:268 `row` — no test that the 10 generated values land in `SCHEMA` order (5 int, 5 string) and that the generator is deterministic (same seed → same first row). The AC requires deterministic data; `bench_ingest` tests the equivalent alignment (`each_column_holds_its_own_value`). Add: two `ingest(1)` runs give equal cells; col 0..4 parse as ints, 5..9 are non-empty words.

6. examples/perf_core.rs:107-113 `main` env handling — `PERF_ONLY` unknown name exits 1 (verified by hand, rc=1). The AC states "never fails on a budget (exit 0)"; an unknown name is not a budget failure, so this is fine. But the budget/`over` rule (`median_ms > budget_ms`) and the `PERF_RUNS` filter (0 or garbage → default) are untested logic inside `main`. Lower priority: extract `over(stats, budget)` / `runs_for(scenario, override)` as pure fns and test them, or accept them as verified by the manual run.

Not findings: UI drawing code (none); the card forbids budget asserts in `cargo test`; `kv_shape_100k` run by hand (median 1.9 ms, JSON line and `PERF_OUT` append verified).

All six are missing-test gaps in the harness helpers; none shows a wrong behaviour in the code as read. Items 1, 2 and 4 are the ones where a silent bug yields a plausible-looking but wrong baseline, which defeats the card's purpose (a trustworthy baseline).




