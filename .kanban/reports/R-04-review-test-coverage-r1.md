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

VERDICT: rework

KANBAN-DONE R-04
