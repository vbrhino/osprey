# M-06 — DB thread protocol and the row Batcher

You implement card M-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/db/protocol.rs` exactly as in `.kanban/architecture.md`: `Command`, `Event`, `Batcher`.
Acceptance criteria in the card; each needs a test (time is injected via `now`, so tests never sleep).

## Constraints
- `Batcher` private fields: `columns`, `current: ResultSet`, `max_rows`, `max_age`, `first_row_at: Option<Instant>`.
- `row_done(now)`: set `first_row_at` if `None`; ready when `current.row_count() >= max_rows` or
  `now - first_row_at >= max_age`. When ready: `std::mem::replace` `current` with a fresh `ResultSet::new(columns.clone())`,
  reset `first_row_at`, return the old one.
- Use `crate::model::result::{ResultSet, ColumnMeta}` and `crate::conn::config::ConnConfig`.

## Pointers
- `.kanban/architecture.md`; `src/model/result.rs` (done, read its API).

## Boundaries
Only `src/db/protocol.rs`.

## Acceptance criteria
- [ ] `row_done` returns `None` until `max_rows` complete rows, then `Some` chunk with exactly `max_rows` rows; the next chunk starts empty
- [ ] with `max_age` elapsed since the chunk's first row, `row_done` returns the chunk even if it holds 1 row
- [ ] the age clock starts at the first row of each new chunk, not at the previous flush
- [ ] `flush` returns the remaining rows, or `None` when the current chunk is empty
- [ ] each chunk carries the batcher's columns

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# M-06 review — test-coverage (r1)

Scope: `git diff build...HEAD` (src/db/protocol.rs only). `cargo fmt --check`, `clippy -D warnings`, `cargo test`: green.
Mutants run on a scratch copy of HEAD.

## Findings

- src/db/protocol.rs:203 (`age_clock_starts_at_the_first_row_of_each_chunk`) — AC3 not pinned. Row b's first `row_done` is at t0+60, the same instant as the previous ship, so "clock starts at previous flush" and "clock starts at first row" give identical results. Mutant `line 114: self.first_row_at = Some(now);` (clock restarts at the ship) passes all 5 tests. Fix: leave a gap between the ship and row b, e.g. ship at t0+60, first `row_done` of b at t0+80, expect `None` at t0+120 (40 ms after b) and `Some` at t0+130. — This is exactly the bug the AC names.
- src/db/protocol.rs:126 — `flush` resetting the age clock is untested. Mutant "delete line 126" passes all tests: the flush test never calls `row_done`, so `first_row_at` is never set. Plausible bug: if M-07 flushes mid-set (e.g. on an idle tick), the next chunk inherits a stale clock and its first row ships at once. Fix: `row_done(t0)`, `flush()`, push a row, `row_done(t0+60)` with max_age 50 → expect `None`.
- src/db/protocol.rs:190-195, 223-236 — the age tests call `row_done` again without completing a new row (a double `row_done` for one row). That breaks the method's own contract ("Marks one row complete"), and the real caller never produces it. The realistic age path is untested: row 1 at t0, row 2 at t0+50 → chunk of 2 rows. Note: in real use a 1-row chunk can only ship by age through a second `row_done`. AC2's "even if it holds 1 row" therefore holds only under misuse or `max_age == 0`. Either test the realistic sequence, or state in the AC/doc that one-row age shipping relies on M-07's tick. — The test hides a gap between the AC and how the API is really used.

No dead or trivial tests. Tests 1, 4 and 5 catch off-by-one at `max_rows`, a lost tail or empty flush, and missing columns on fresh chunks.



