# M-12 — Session: pure UI state reducer for worker events

You implement card M-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/session.rs` exactly as in `.kanban/architecture.md`. Acceptance criteria in the card; each needs a test.

## Constraints
- `Status` derives `Default` with `#[default] Idle`.
- `apply` is one `match` on `Event`. A `ResultStarted` with a `set_index` beyond `sets.len()` pushes empty sets up to it.
- No egui, no channels, no time calls (elapsed comes from the event).

## Pointers
- `src/db/protocol.rs`, `src/model/result.rs` (done).

## Boundaries
Only `src/ui/session.rs`.

## Acceptance criteria
- [ ] `start_query` increments `query_id`, clears `sets`, sets `Running { rows: 0 }` and returns the new id
- [ ] events whose `query_id` is not the current one change nothing
- [ ] `ResultStarted` creates the set at `set_index`; `Rows` appends to that set and adds to `Running.rows`
- [ ] `QueryDone` → `Done { rows, elapsed }`; `QueryFailed` → `Failed(message)` and keeps the rows already received
- [ ] `Connected` sets `server` and clears `connect_error`; `ConnectFailed` sets `connect_error`; `Disconnected` clears `server` and, if a query was running, sets `Failed("disconnected")`
- [ ] an `append` `CapacityError` sets `Failed("result too large")`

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

### architecture
# Review M-12 — architecture — r1

Scope check: `git diff build...HEAD` touches only `src/ui/session.rs`. `Status`, `Session` and the `start_query` / `is_running` / `apply` signatures match `architecture.md`. No egui, no I/O, no new traits or generics. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are clean (7 session tests pass, 1 ignored).

## Findings

- `src/ui/session.rs:85-99` (`QueryDone` / `QueryFailed` arms) and `:120-131` (`add_rows`): the only guard is `query_id == self.query_id`. Once the current query reaches `Failed`, nothing stops its own later events. The worker does not know the UI rejected a chunk, so it keeps streaming and then sends `QueryDone`, which overwrites `Failed("result too large")` with `Done { rows: total_rows }`. A later, smaller `Rows` chunk can still `append`, so the set gets a hole in the middle with no visible error.
  - Why it matters: the acceptance criterion "CapacityError sets Failed" holds only until the next event. In the real flow the user sees `Done` over a silently truncated grid, which is the corruption this story exists to prevent.
  - Fix: treat `Failed` as terminal for the current query. Ignore `ResultStarted`, `Rows`, `QueryDone` and `QueryFailed` unless `query_id == self.query_id && self.is_running()`. Add a test: capacity failure, then `QueryDone`, and `Failed` stays. The test needs a seam smaller than 4 GiB, or put the assertion in the existing ignored test.
- `src/ui/session.rs:117-125` (`add_rows`, the `set.columns().is_empty()` branch): `Rows` without a prior `ResultStarted` silently takes the chunk's columns. The protocol always sends `ResultStarted` first, so this branch handles a case that cannot happen and would hide a worker bug. Minor and not blocking: drop it and rely on `append`'s `debug_assert`, or keep it and say in the doc comment that it is defensive.




### test-coverage
# M-12 review — test-coverage, round 1

Checked: `cargo fmt --check`, `clippy -D warnings` clean; `cargo test session` 7 ok / 1 ignored; `cargo test --release session -- --ignored` → `a_result_too_large_fails_the_query` ok (1.3 s).

AC1–AC5 each have a test that fails on the obvious mutations: id reuse, sets not cleared, missing guard on any of the four query events, set appended instead of indexed, chunks counted instead of rows, `Done` rebuilt from received rows, sets cleared on `QueryFailed`, `Disconnected` failing a finished query.

## Findings

- `src/ui/session.rs:394-432` (AC6) — the test stops right after the failing `Rows`. The worker cannot see the UI-side `CapacityError`: it keeps streaming and ends with `QueryDone` for the same `query_id` (M-08 AC: "`QueryDone` after the last batch"). `apply` then overwrites `Failed("result too large")` with `Done { .. }` (`session.rs:87-96`), so the user never sees the failure and gets a truncated grid labelled as complete. No test catches this. Once the test applies the trailing events of the real stream (more `Rows`, then `QueryDone` for `id`), it has to assert that the status stays `Failed("result too large")`. That test fails today, so the reducer needs a guard too (for example: only `Running` moves to `Done`/`Failed`). The same test should also assert that `Running.rows` does not grow after the failure.
- `src/ui/session.rs:392-393` (AC6) — the only test for AC6 is `#[ignore]` and needs 4 GiB+ of RAM, so `cargo test` never checks the `too_large → Failed` wiring. This follows the precedent in `model/result.rs`, so it is not blocking on its own. But the finding above can be tested without filling the arena: a test that starts in `Failed(..)` (set directly or via `QueryFailed`) and then applies `QueryDone`/`Rows` exercises the same guard and runs in the normal suite.
- `src/ui/session.rs:121-123` — the branch "a set that never got a `ResultStarted` takes the chunk's columns" has no test. Every test sends `ResultStarted` before `Rows`. If the branch is removed, chunks get appended to a set with no columns (a `debug_assert` panic in debug, garbage rows in release), and no test fails. Add a test that sends `Rows` at a fresh `set_index` without `ResultStarted` and asserts the set's columns, `row_count` and `Running.rows`.



