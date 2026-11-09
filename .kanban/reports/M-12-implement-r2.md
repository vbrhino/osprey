# M-12 — implement report (r2)

Branch `kanban/M-12`, commit `ffc9d32` "M-12: address review: Failed ends its query, gap sets take
the chunk's columns" (on top of r1 `f87772c`). Only `src/ui/session.rs` touched (+127/−18; card
total 542 lines, one file). Nothing pushed.

## Findings fixed

| Finding (seat) | Fix |
|---|---|
| architecture (rework) + test-coverage (rework): the only guard was `query_id == self.query_id`, so a query that reached `Failed` kept accepting its own stream — the worker cannot see a UI-side rejection, keeps streaming and sends `QueryDone`, which overwrote `Failed("result too large")` with `Done { rows: total_rows }` over a silently truncated grid; a later smaller `Rows` chunk could still `append` | new private `accepts(query_id) = query_id == self.query_id && self.is_running()`, used as the guard on all four query arms (`ResultStarted`, `Rows`, `QueryDone`, `QueryFailed`); `Failed` is terminal for its query. Tests: `a_failed_query_ignores_the_rest_of_its_stream` (non-ignored, via `QueryFailed`) and the trailing-events block added to the ignored capacity test. |
| test-coverage: the "set that never got a `ResultStarted` takes the chunk's columns" branch had no test — removing it broke nothing | `rows_at_a_fresh_set_index_bring_their_own_columns`: `Rows` at a gap index without `ResultStarted`, asserting the set's columns, `row_count`, `Running.rows`, and that a second chunk then appends normally. Removing the branch now panics on `ResultSet::append`'s column-count `debug_assert` (verified). |
| architecture (minor): that branch handles a case the protocol never produces — drop it or mark it defensive | kept and documented as defensive in its doc comment (`append` would shift offsets against a column count that is not its own); the guard's doc states why a failed query is closed. |
| code-guidelines (taste): `while self.sets.len() <= set_index { push(default) }` | `if set_index >= self.sets.len() { self.sets.resize_with(set_index + 1, ResultSet::default); }` — one call, one reallocation. |
| code-guidelines (taste): `too_large` bool + `if / else if let` in `add_rows` | early `return` after `if let Err(CapacityError) = set.append(chunk) { self.status = Failed(…); return; }`; the `too_large` flag is gone. |

Public surface unchanged and still exactly the architecture signatures: `Status` (with `#[default]
Idle`), `Session` (five public fields, `#[derive(Default)]`), `start_query`, `is_running`, `apply`.
`accepts`, `set_at` and `add_rows` are private. Still one `match` on `Event` in `apply`, no egui, no
channels, no time calls, no `#[allow(..)]`, no `unwrap`/`expect` outside tests, no `Cargo.toml` change.

## Tests now in the file (10: 9 run, 1 ignored)

| Test | Bug it catches |
|---|---|
| `start_query_returns_a_new_id_and_clears_the_previous_result` | reused id / sets kept → old result shows while the new query runs |
| `events_of_an_older_query_change_nothing` | missing id guard → a replaced query's rows, totals, failure land on the current one |
| `result_started_creates_the_set_at_its_index` | `set_index` past the end → panic, or sets pushed into 0,1,2 instead of their index |
| `rows_at_a_fresh_set_index_bring_their_own_columns` **(new)** | chunk appended to a 0-column gap set → `debug_assert` panic in debug, garbage rows in release |
| `rows_extend_their_own_set_and_count_towards_running` | chunk into the wrong set, or chunks counted instead of rows |
| `query_done_reports_the_totals_of_the_worker` | `Done` rebuilt from the UI's own count, or `elapsed` dropped |
| `query_failed_keeps_the_rows_already_received` | failure clears the sets → partial result thrown away |
| `a_failed_query_ignores_the_rest_of_its_stream` **(new)** | **the r1 defect**: late `Rows`/`ResultStarted` extend a failed query's grid and its `QueryDone` relabels it `Done` |
| `connection_events_track_the_server_and_end_a_running_query` | stale `connect_error` beside a live server; connection lost mid-query left `Running`; `Disconnected` overwriting a finished `Done` |
| `a_result_too_large_fails_the_query` (`#[ignore]`, extended) | `CapacityError` swallowed → offsets wrap; and (new block) the query's trailing `Rows` + `QueryDone` reopening/relabelling a `Failed("result too large")` query |

Mutation check — each applied, suite run, file restored byte-identical (`diff` clean):

| Mutation | Caught by |
|---|---|
| `accepts` back to `query_id == self.query_id` (r1 behaviour) | `a_failed_query_ignores_the_rest_of_its_stream` |
| column-adoption branch removed | `rows_at_a_fresh_set_index_bring_their_own_columns` (panic at `model/result.rs:90`) |
| `CapacityError` swallowed (`append(chunk).ok()`) | `a_result_too_large_fails_the_query` (under `--ignored`) |
| padding off by one (`resize(len.max(set_index), …)`) | six tests, incl. `result_started_creates_the_set_at_its_index` |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy `Finished dev profile` with no warnings; `70 passed; 0 failed; 2 ignored`
(the two ignored tests are M-03's `capacity_error_instead_of_wrapping_offsets` and this card's
4 GiB capacity test). Per-file: `cargo test -q --lib session` → `9 passed; 1 ignored`.
The ignored test was run by hand and passes with its new trailing-event block:
`cargo test -q --lib -- --ignored ui::session` → `1 passed`, 1.7 s. `cargo fmt` left the tree clean;
the commit contains only `src/ui/session.rs`.

## Left open

- AC 6's own test still needs a real 4 GiB arena (`append` reports `CapacityError` exactly when the
  arena passes `u32::MAX` bytes), so it stays `#[ignore]` like M-03's and does not run in the default
  suite. What r2 fixes is now covered in the normal suite by `a_failed_query_ignores_the_rest_of_its_stream`.
- Consequence of the terminal guard, stated for the record: a duplicate `QueryDone` after `Done` is
  ignored too (first `Done` wins), and a `QueryFailed` that arrives after `Disconnected` set
  `Failed("disconnected")` does not replace that message. Connection events (`Connected`,
  `ConnectFailed`, `Disconnected`) stay outside the query guard — they are not query-scoped, so
  `Disconnected` still clears `server` even when nothing is running.
- `App` (M-13) must call `start_query()` before sending `Execute`: with the guard, events of a query
  the session never started (`query_id` 0, status `Idle`) are dropped. That is the intended contract,
  worth a line in M-13's brief.
- `Session` still derives only `Default` (as designed) — no `Clone`/`Debug`; tests assert field by
  field. If M-13 wants to snapshot or print a session it adds the derives there.

KANBAN-DONE M-12
