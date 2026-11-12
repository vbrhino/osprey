# F-14 — Filter any result locally (Ctrl+F)

You implement card F-14 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-14-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Grid helpers (removes "filtering free-query results" from deferred scope).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/model/` (pure), `src/ui/app/**`, `src/ui/grid.rs`, `examples/perf_core.rs`.

## Acceptance criteria
- [ ] 1 000 000 rows filter in under 1 s release (perf scenario)
- [ ] clearing restores order and sort; copy and export follow the filter (tested)
- [ ] case-insensitive by default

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

### architecture
# F-14 review — architecture (round 1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass. Diff stays inside the files the card needs; no `Cargo.toml`/`lib.rs` change; channel is `std::sync::mpsc`; worker is a short-lived thread like sort/export.

Findings:

- src/ui/app/filter.rs:~180 (`sync_filter`: `let set = set.clone();`) — deep-copies the whole `ResultSet` (`text`, `ends`, `nulls` are plain `Vec`/`String`) on the UI thread, on every change of the filter text. At 1 000 000 rows x 10 columns that is a 100+ MB memcpy per keystroke, plus one more copy alive per overlapping thread. Sort pays this once per header click; the filter pays it per keystroke. Breaks "the UI never blocks" for the 1 M-row case the card targets (the perf example measures only `filter_rows`, not this clone).
- src/ui/app/filter.rs:~175 (`sync_filter`) — no debounce and no cancel: each keystroke spawns a new thread (each fanning out to up to 8 scan threads) while the superseded scans run to completion. Typing `invoice` over 1 M rows queues 7 full scans, then discards 6 answers. Wasteful; combined with the clone above it multiplies memory. Fix with the clone: either share the set without copying (e.g. `Arc`-held sets) or start a scan only after the text has been stable for a short moment, and let a stale scan stop early (shared `AtomicBool`/serial checked per chunk).
- src/ui/app/filter.rs:`Answer::holds` — compares tab, slot, sort and row count but not `query_id`. After a re-run that returns the same row count while the results area is not drawn (so `sync_filter` does not run), `order_in` can still apply an old row list to new rows used by copy/export/aggregate. Narrow, but the sort side guards this with `query_id`; keep `query_id` in the check.
- src/ui/app/filter.rs `live` / `wanted_filter`, src/ui/app/view.rs:~580 — the "sorted column of this slot" computation (`sorted_slot == Some((tab.id, slot))` then `tab.order` mapped to `(col, descending)`) is now written three times, and `sort.rs::sorted_of` is a fourth copy. One shared helper (taking `&Tab`, `sorted_slot`, `slot`) removes the drift risk.
- src/ui/app/filter.rs:`Asking::same_rows` — clones `self` and `other` (including both needle strings) to compare all-but-needle. Compare the fields directly.
- src/ui/app.rs `filter_box` — one box for the whole app, not per tab: its text keeps filtering whatever tab/result is selected next, which can surprise. Judgement call; acceptable if intended, but then it should be written down.





### test-coverage
# F-14 review — test-coverage (r1)

Ran `cargo test -q filter`: 44 pass. Findings:

1. src/ui/app/filter.rs:261 — `grouped` (`1 204 000` format) has no test — the card names this exact display; an off-by-one in the thousands separator (`1 000`, `100`, `0`, `1000000`) goes unnoticed. Test needs only a pure unit test.
2. src/ui/app/tests/filter.rs (whole file) — clearing is only tested via Esc. Criterion "clearing restores order and sort": emptying the text (`wanted_filter` → None → `filtered = None`), and the X button, are untested. A bug where an emptied box keeps the old answer (hidden rows) passes all tests.
3. src/model/filter.rs:128 — comment says "accents fold too" but the test asserts `école` does NOT match `ecole`. Test passes but states the wrong contract; fix comment. Also no case: non-ASCII cell + ASCII needle (`(false, _)` arm with `ascii=true`, e.g. cell `Éa`, needle `A`), nor ASCII cell + non-ASCII needle returning false. A bug swapping/merging those arms is not caught.
4. src/model/filter.rs (tests) — `base` containing an index ≥ `row_count`, or `base` shorter/longer than the set, is untested; the `< rs.row_count()` guard and `.min()` are untested defences.
5. src/model/filter.rs `a_big_set_filters_like_a_small_one` — ASCII-only cells, a one-column set; the threaded path with `base` (`Some`) and the non-ASCII slow path are unexercised. A chunk-offset bug with `base` passes.
6. examples/perf_core.rs:226 — the 1M-row perf scenario (criterion 1) discards the result: nothing checks that `éa` actually matches rows in the generated data. If the generator never produces `é`, the scenario measures a scan with zero hits and the budget is still green; also the slow path may be bypassed for most cells. Assert a non-zero, non-full match count.
7. src/ui/app/aggregate.rs:26,75 + src/ui/app/export.rs:213 — aggregate is keyed on the filter serial, and the cell-selection → source row mapping goes through the filtered order. No test: selection/aggregate under a filter (wrong rows summed / copied cell from the unfiltered row) and aggregate invalidation on filter change both go uncaught. `source_row` under a filter is the most plausible regression.
8. src/ui/app/filter.rs:172 `sync_filter` / `drain_filters` — stale answers (needle changed or rows/sort changed while a thread runs), `same_rows` dropping the old answer, and "no filtering while `Status::Running`" are untested. Stale-answer handling is the core race of an async filter; a bug applying an old answer to new text passes.
9. src/ui/app/filter.rs:104 — Ctrl+F restriction to `Set`/`Pinned` tabs untested (Ctrl+F on Plan/messages tab must not open the box); no test that Ctrl+F re-focus keeps typed text.
10. src/ui/app/tests/filter.rs `sorting_a_filtered_set_orders_the_kept_rows` — the expected `[2,0,3]` is also what you get if the sort ignores the filter and the filter is re-run on the sorted base; the test cannot tell the two paths apart, and it does not assert the sort arrow (view.rs `local` logic) while filtered. Also the count text `N of M` is only asserted for `3 of 4`, not the `…` placeholder or the grouped form.
11. src/ui/app/tests/sort.rs:4 — only mechanical `order_of` signature update; fine, no finding.

Not a finding: `export`/`copy` follow the filter (covered, incl. sort order kept); case-insensitive default covered at model and app level.




