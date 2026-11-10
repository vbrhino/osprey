# P-04 — Protocol: allow_write, explain, definition, catalog, cancel flag

You implement card P-04 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-04-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Add the round's protocol shapes from `.kanban/architecture.md` with placeholder behaviour.

## Constraints
- No new tests (data shapes only).

## Boundaries
`src/db/protocol.rs`, the arms and the `cancel` field in `src/db/worker.rs`, `src/ui/session.rs` arms;
elsewhere only the compile fix (`allow_write: false` in `Command::Execute` literals, `cancel` in
`WorkerHandle` literals).

## Acceptance criteria
- [ ] `Command`, `Event`, `WorkerHandle` match `architecture.md`
- [ ] `cargo test -q` and the live suite compile and stay green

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
# P-04 review — test-coverage, round 1

Scope: `git diff build...HEAD` (172b783). `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` green (260 unit; live suite compiles, 22 ignored).

AC1 (shapes match `architecture.md`) is enforced by the compiler; no test needed. AC2 green. Findings are on the scoped placeholder behaviour, which has no test.

## Findings

- `src/db/worker.rs:265` — `Command::LoadCatalog { .. } => true` is untested. `handle` returning `false` ends the DB thread; a typo or a later edit to `false` kills the worker silently and every following command goes unanswered. No test would fail. Fix: add `LoadCatalog` to the command list in `notify_fires_once_per_event` (`worker.rs:647`) before `Disconnect`; the existing asserts (2 events, `Disconnected` answered, `notify` == 2) then also prove "no event, no notify, thread stays alive".
- `src/db/worker.rs:247-263` — the `Explain` → `QueryFailed { query_id, "not implemented" }` and `Definition` → `DefinitionFailed { request_id, "not implemented" }` placeholders are untested. The UI drops answers under another id, so a wrong id (or a wrong event kind, e.g. `ExploreFailed`) leaves the request hanging forever with nothing on screen. Fix: two tests in the `execute_without_a_connection_answers_its_own_query` style that assert the id comes back in the matching failure event. They go when P-06/P-08 replace the arms; until then they pin the shape the UI cards build against.
- `src/ui/session.rs:106-114` — scope says the new events change nothing in the session; no test covers `Plan`, `Definition`, `DefinitionFailed` or `Catalog`. `Plan` carries the `query_id` of the running query, so a reducer that later treats it like `QueryDone`/`QueryFailed` would rewrite the status of the query on screen unnoticed. Fix: add the four events (with `Plan.query_id` = the running `id`) to the loop in `explorer_events_leave_the_session_unchanged` (`session.rs:562`), and widen its comment.

Not a finding: `WorkerHandle.cancel` is only created (`false`) and read by nothing yet; a test would assert trivia. Its behaviour belongs to P-05.



