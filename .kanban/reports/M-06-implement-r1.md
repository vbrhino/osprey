# M-06 — implement report (r1)

## Changed files

- `src/db/protocol.rs` (only file touched, +264 lines)
  - `Command` — `Connect(ConnConfig)`, `Execute { query_id, sql }`, `Disconnect`, `Shutdown`, exactly as in `.kanban/architecture.md`.
  - `Event` — `#[derive(Debug)]`, the seven variants from the design, unchanged signatures.
  - `Batcher` — private fields `columns`, `current: ResultSet`, `max_rows`, `max_age`, `first_row_at: Option<Instant>`;
    `new`, `current`, `row_done(now)`, `flush`. `row_done` sets `first_row_at` when `None`, is ready at
    `current.row_count() >= max_rows` or `now - first_row_at >= max_age`, then clears `first_row_at` and
    `std::mem::replace`s `current` with `ResultSet::new(columns.clone())`, returning the old chunk.
    `flush` returns the chunk when it holds a complete row, else `None`.
  - Tests in `#[cfg(test)] mod tests` at the bottom: 5 tests, one per acceptance criterion, no sleeps
    (`now` injected as `Instant`).

No other file changed; `Cargo.toml` untouched, no new dependency, no `#[allow(..)]`, no `unwrap`/`expect`
outside tests.

## Tests

| acceptance criterion | test |
|---|---|
| `row_done` None until `max_rows`, then exactly `max_rows`; next chunk empty | `row_done_ships_exactly_max_rows_and_starts_the_next_chunk_empty` |
| `max_age` elapsed ships a 1-row chunk | `row_done_ships_one_row_once_max_age_passed` (also checks 49 ms → None) |
| age clock starts at the first row of each chunk | `age_clock_starts_at_the_first_row_of_each_chunk` |
| `flush` returns the remainder, `None` when empty | `flush_returns_the_remainder_and_none_when_nothing_is_collected` |
| each chunk carries the batcher's columns | `every_chunk_carries_the_batcher_columns` |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Result: green. `cargo fmt` no changes, clippy no warnings, `cargo test -q` →
`test result: ok. 25 passed; 0 failed; 1 ignored` (the ignored test is M-03's 4 GiB capacity test).

## Commit

`110e0df M-06: DB thread protocol and the row Batcher` on branch of this worktree (not pushed).

## Open points

- `row_done` starts the age clock at the `now` of the first call for a chunk, per the brief. A worker that
  calls `row_done` only per row therefore only sees an age flush on the next row (or via `flush`); M-08
  should call `flush` after the last row of a result set.
- `flush` treats a chunk with only a partial trailing row (cells but no complete row) as empty and keeps
  those cells in `current`. `ResultSet::append` in M-12 would then shift rows, so the worker must push
  whole rows only — no guard added here, the design fixes `row_done` as the row boundary.
- `Command` has no derives (the design lists none); M-07/M-13 add `Debug`/`Clone` only if they need them.

KANBAN-DONE M-06
