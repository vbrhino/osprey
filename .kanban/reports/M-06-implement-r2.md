# M-06 — implement report (r2, rework)

Round 1 is on the branch (`110e0df`). This round addresses the review findings; only
`src/db/protocol.rs` changed (+62 / -51).

## Findings fixed

| finding | fix |
|---|---|
| test-coverage: AC3 not pinned — row b's first `row_done` was at the same instant as the previous ship, mutant "clock restarts at the ship" survived | `age_clock_starts_at_the_first_row_of_each_chunk`: ship by age at t0+60, first `row_done` of the new chunk at t0+80, `None` at t0+120 (40 ms after that row, 60 ms after the ship), `Some` at t0+130 |
| test-coverage: `flush` resetting the age clock untested — mutant "delete the reset" survived | `flush_returns_the_remainder_and_starts_a_fresh_age_clock`: `row_done(t0)` → `flush()` → push a row → `row_done(t0+60)` with `max_age` 50 → `None`, then `flush()` returns the tail |
| test-coverage: age tests called `row_done` twice for one row, hiding the real age path | age test is now the realistic trickle: row a at t0, row b at t0+49 → `None`, row c at t0+50 → chunk of 2 rows. Every `row_done` in the file now follows exactly one completed row. The 1-row caveat is stated in the `row_done` doc (see open points) |
| architecture + code-guidelines: `Execute.sql` doc said "already split into batches", contradicting the single `String` and `architecture.md` (the worker splits) | doc now: "The script to run; the DB thread splits it into batches on `GO`." |
| code-guidelines: `is_none()` + `is_some_and()` two-step in `row_done` | `let first = *self.first_row_at.get_or_insert(now);` then one `ready` expression |
| code-guidelines: identical reset+`mem::replace` block in `row_done` and `flush` | private `fn take_chunk(&mut self) -> ResultSet` (no public item added, no test of it) |
| code-guidelines: `Command` not `Debug` without a reason | doc on `Command`: not `Debug` because a derived `Debug` would print `ConnConfig`'s password |

Not applied (deliberate): dropping the `columns` field in favour of `current.columns()` — the brief fixes
the private fields of `Batcher` and includes `columns`.

## Mutation check (scratch, reverted after)

| mutant | result |
|---|---|
| `row_done`: clock restarts at the ship (`first_row_at = Some(now)`) | killed by `age_clock_starts_at_the_first_row_of_each_chunk` |
| `flush`: keeps the clock | killed by `flush_returns_the_remainder_and_starts_a_fresh_age_clock` |
| `take_chunk`: clock never reset | killed by both |

Also checked the stale-target-dir warning from the architecture review: `cargo test --lib -- --list`
lists all five `db::protocol` tests in this worktree's target dir and they run.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt` no changes after the run, clippy no warnings, `cargo test -q` →
`test result: ok. 25 passed; 0 failed; 1 ignored` (ignored = M-03's 4 GiB capacity test).

## Commit

`07c39c7 M-06: address review: age-clock tests pin the real row sequence, take_chunk, Execute.sql doc`
(not pushed).

## Open points

- AC2's "returns the chunk even if it holds 1 row" is not reachable through one `row_done` per row: a chunk
  smaller than `max_rows` ages out only on a later call, so the shipped chunk then holds ≥2 rows, unless
  `max_age == 0`. Documented on `row_done` ("the DB thread has to reach another row, or end the set with
  `flush`"). If the board wants the literal 1-row case, M-07 needs an idle tick that calls `row_done`, or
  AC2 should be reworded to "a chunk smaller than `max_rows`".
- `flush` treats a chunk with only a partial trailing row as empty and keeps those cells in `current`;
  the worker must push whole rows only. No guard added — `row_done` is the row boundary by design.
- `Command` still has no derives (design); M-07/M-13 add what they need, `Debug` would leak the password.

KANBAN-DONE M-06
