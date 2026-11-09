# M-12 — implement report (r1)

Branch `kanban/M-12`, commit `f87772c` "M-12: session reducer: one match on Event, stale query ids
dropped, sets by index". Only `src/ui/session.rs` touched (+433/−0; the file held only its module doc).

## What is in the file

Public surface is exactly the architecture signatures, nothing added:

| Item | Notes |
|---|---|
| `Status` | `#[derive(Clone, Debug, Default, PartialEq)]`, `#[default] Idle` (per brief). |
| `Session` | `#[derive(Default)]`, the five public fields as designed. |
| `start_query` | `query_id += 1`, `sets.clear()`, `Running { rows: 0 }`, returns the new id. |
| `is_running` | `matches!(status, Running { .. })`. |
| `apply` | one `match` on `Event`. The four query-carrying arms carry the guard `if query_id == self.query_id`; a final arm lists those same four variants and does nothing, so a new `Event` variant still forces a decision. |

Private helpers (no public items): `set_at(set_index)` grows `sets` with empty sets up to the index
(padding for a `ResultStarted` beyond `sets.len()`), and `add_rows` appends a chunk to its set,
counts its rows into `Running.rows`, and maps `append`'s `CapacityError` to `Failed("result too large")`.

Behavioural choices worth a reviewer's eye:

- `Rows` for a set that never got a `ResultStarted` (a padded placeholder, 0 columns) takes the
  chunk's own columns instead of appending to it — appending into a 0-column set trips
  `ResultSet::append`'s `debug_assert_eq!` on column count, i.e. a panic in debug and silent
  corruption in release. A chunk always carries its columns (the `Batcher` builds them).
- `QueryFailed` and `Disconnected` never touch `sets`: the rows already streamed stay readable.
- `Disconnected` only writes `Failed("disconnected")` while `is_running()`; a `Done`/`Failed`
  status survives it.
- `Done.rows` is the worker's `total_rows`, not a recount of what the UI received; `elapsed` comes
  from the event — no time calls in this file.
- No egui, no channels, no `unwrap`/`expect` outside tests, no `#[allow(..)]`, no dependency changes.

## Tests (8, all in `#[cfg(test)] mod tests`)

| Test | Bug it catches |
|---|---|
| `start_query_returns_a_new_id_and_clears_the_previous_result` | reused id / old sets kept → the previous result shows while the new query runs |
| `events_of_an_older_query_change_nothing` | missing `query_id` guard → a replaced query's rows, totals and failure land on the current one (also asserts a *current* event still applies, so the guard cannot degrade into "ignore everything") |
| `result_started_creates_the_set_at_its_index` | `set_index` past the end → panic, or sets pushed into 0,1,2 instead of their index |
| `rows_extend_their_own_set_and_count_towards_running` | chunk appended to the wrong set, or chunks counted instead of rows |
| `query_done_reports_the_totals_of_the_worker` | `Done` rebuilt from the UI's own count, or `elapsed` dropped |
| `query_failed_keeps_the_rows_already_received` | failure clears the sets → the partial result is thrown away |
| `connection_events_track_the_server_and_end_a_running_query` | stale `connect_error` next to a live server; a connection lost mid-query left `Running` forever; `Disconnected` overwriting a finished `Done` |
| `a_result_too_large_fails_the_query` (`#[ignore]`) | `CapacityError` swallowed → offsets wrap and the grid reads garbage |

Mutation check — each mutation was applied, the suite run, the file restored byte-identical
(`diff` clean). Nine mutations of the reducer, nine caught:

| Mutation | Caught by |
|---|---|
| `Rows` arm without the id guard | `events_of_an_older_query_change_nothing` |
| `start_query` without `sets.clear()` | `start_query_…`, `events_of_an_older_query_change_nothing` |
| `received = 1` (count chunks, not rows) | `rows_extend_…`, `start_query_…` |
| rows always into the last set | `rows_extend_…` |
| `ResultStarted` pushes instead of placing at `set_index` | `result_started_creates_the_set_at_its_index` |
| `QueryFailed` clears `sets` | `query_failed_keeps_the_rows_already_received` |
| `Disconnected` always sets `Failed` | `connection_events_…` |
| `Connected` keeps `connect_error` | `connection_events_…` |
| `CapacityError` ignored | `a_result_too_large_fails_the_query` (only under `--ignored`, see below) |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy `Finished dev profile` with no warnings, `68 passed; 0 failed; 2 ignored`
(the two ignored tests are M-03's `capacity_error_instead_of_wrapping_offsets` and this card's
`a_result_too_large_fails_the_query`, both 4 GiB fills). `cargo fmt` left the tree clean; the commit
contains only `src/ui/session.rs`. Nothing pushed.

The ignored test was run once by hand and passes:
`cargo test -q --lib -- --ignored ui::session` → `1 passed`, 3.3 s (peak ≈ 4.1 GiB RSS).

## Left open

- AC 6 (`CapacityError` → `Failed("result too large")`) is only testable with a real 4 GiB arena:
  `ResultSet::append` reports it exactly when the arena passes `u32::MAX` bytes, so there is no
  cheap seam. The test follows M-03's precedent (`#[ignore = "fills a 4 GiB arena"]`) and therefore
  does not run in the default suite — the overseer's functional check, or a CI run with `--ignored`,
  is where it earns its keep.
- A duplicate `ResultStarted` for an index that already holds rows replaces that set and drops them.
  Not defended: M-08 sends one `ResultStarted` per set, `set_index` 0, 1, … across all batches.
- `Rows` arriving after `QueryDone` of the same query still extend the set but no longer count
  (only `Running` counts). The worker ends a query with `QueryDone`/`QueryFailed`, so this cannot
  happen today; it is stated here because it is a deliberate asymmetry in `add_rows`.
- `Session` derives only `Default` (as designed), so it is neither `Clone` nor `Debug`; tests assert
  field by field. If M-13 wants to snapshot or print a session it will have to add the derives —
  out of scope for this card.

KANBAN-DONE M-12
