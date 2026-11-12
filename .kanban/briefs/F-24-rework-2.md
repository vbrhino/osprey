# F-24 — Kill session from Activity

You implement card F-24 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-24-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
A write, deliberately behind the gate (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/ui/app/**`, `src/ui/run_gate.rs` if needed.

## Acceptance criteria
- [ ] refused on a read-only profile without the single-use override (tested)
- [ ] never offered for the app's own session
- [ ] a permission error is shown verbatim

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
# F-24 review — architecture

Scope: `git diff build...HEAD` (7 files). No new modules beyond `ui/app/kill.rs`; threading untouched (kill rides `send_run`, DB thread owns the client, UI does not block).

## Findings

1. src/ui/app/follow.rs:90-101 — **Kill entry is unreachable in the real UI.** `follow_link` destructures `(profile_id, tab.table(), set_of(..))` and returns early when the tab is not a table tab (`TabSource::Table`). The Activity result is a free-query tab, so `tab.table()` is `None` and the new `kill_session` branch (line 98-100) never runs. The grid shows `Kill session…` (view.rs:858) and a click does nothing. Tests call `app.kill_session(..)` directly (tests/kill.rs), so they cannot catch it. Feature is dead on arrival; needs a dispatch that does not depend on a table tab and a test that goes through `GridAction::Follow`.
2. src/ui/app/follow.rs:97-100 + view.rs:858 — **Kill dispatched by positional coupling.** Meaning of `link` is "index == `targets.len()`", relying on `follows.grid.extend(kill_link)` happening after `follows_of` in a different file. Any change to how entries are appended breaks it silently, and it overloads a function documented as "following a foreign key". Give the kill entry its own identity (e.g. a separate `GridAction`/label match in view.rs:918 before `follow_link`) instead of an implicit index.
3. src/ui/app/kill.rs:27-35, view.rs:858 — **Entry offered on the app's own session row.** AC "never offered for the app's own session" is only met as "refused after click" (implement r1 admits this). `kill_link` is per-set, not per-row; `GridLink` has no row filter. Either the grid action is filtered per row within the card's boundary, or this is an AC gap to escalate to the overseer; as built the AC is not satisfied.
4. src/ui/app/run.rs (4 hunks) — `override_on`, `blocked`, `refused_while_running`, `ask` widened to `pub(super)`. Minimal and acceptable, but it duplicates the gate preamble (`blocked`/`refused_while_running`/read-only check) of the run path in `kill_session`; check `architecture.md` names a shared entry before accepting a second copy of the gate logic. Low severity.
5. src/ui/app/kill.rs:99 — `current_database().unwrap_or_default()` passes an empty database name into the question when none is selected; harmless but untested. Low.

## Not findings
- Extra tab per kill (`send_kill`) is a deliberate choice to show server errors verbatim; consistent with the AC.
- No traits/generics added; no `Cargo.toml`/`lib.rs` changes.





### code-guidelines
# F-24 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: clean.

- src/ui/app/follow.rs:91-97 — `follow_link` destructures `tab.table()` in its first `let ... else`; an Activity result sits in a `TabSource::Free` tab, so `table` is None and the fn returns before the new `link == targets.len()` branch. `follows_of` also returns early for non-table tabs (empty `targets`). The Kill entry is drawn (view.rs `kill_link`) but clicking it does nothing; tests call `kill_session` directly and never go through `follow_link`. Feature unreachable in the app.
- src/ui/app/follow.rs:98-102 — kill dispatch smuggled into the foreign-key follow path via index arithmetic (`link == targets.len()`), coupled to the order `kill_link` is appended in view.rs. Fragile; better a distinct `GridAction`/dispatch before the table lookup (fixes the point above too).
- src/ui/app/kill.rs:48-62 — `cell` closure allocates a `String` per column (`str::to_owned`) and `shown` allocates again, then statement is collected into another `String`. Borrow `&str` from `set` instead; only the final `format!` needs to allocate. Not hot, minor.
- src/ui/app/kill.rs:117-118 — `kill.clone()` twice in `send_kill`; `title`/`set_text` could take one clone and move `kill` into `send_run` after (already moves last, so only one clone is needed: `tab.title = kill.clone(); tab.editor.set_text(kill.clone())` → second can borrow if the API allows).




### test-coverage
# F-24 review — test-coverage (r1)

`cargo test -q`: 1360 passed. 4 new tests in `src/ui/app/tests/kill.rs`.

## Findings

1. `src/ui/app/tests/kill.rs:84` (`the_apps_own_session_is_never_killed`) — AC "never offered for the app's own session" is tested only as a refusal after `kill_session` is called directly. `kill_link` (`kill.rs:33`) is row-independent, so the menu still offers `Kill session…` on the own row. No test checks the offer, so a menu that offers it on the own row passes. Needs a test of what the menu lists per row, or a row-aware `kill_link`/menu plus that test.
2. `src/ui/app/follow.rs:98` — the real entry path (menu click → `link == follows.targets.len()` → `kill_session`) has no test. Every test calls `kill_session` directly. An off-by-one against `follows.grid` order (view.rs:859 extends after the FK links), or a kill entry that opens a foreign-key follow, would pass all four tests. Needs a test that clicks the kill entry (with and without FK entries) and reaches the question.
3. `src/ui/app/kill.rs:33` `kill_link` — pure helper, untested. Missing: a set without `is_me` or `session` gets no entry; a set with both gets one anchored on the `session` column. Without this, the entry could leak into every result or never appear.
4. `src/ui/app/kill.rs:48` `target_of` — pure helper, untested for edge cases: non-numeric `session`, missing `statement_text` ("(none running)"), a statement over 400 chars (truncation), `is_me` of "0"/missing. Scope names the dialog content (session, login, host, open transactions, statement), yet no test asserts the question text. `the_override_unlocks_one_kill…` (kill.rs:67) says "naming the session" but never reads `confirm.dialog.reason`; dropping login/host/open_tx from the text passes.
5. `src/ui/app/tests/kill.rs:61` — the read-only refusal is tested only with the override off. The ordering "own session before read-only" and the `blocked`/`refused_while_running` early returns are untested (a kill during a running query or open question). Low priority.
6. `src/ui/app/tests/kill.rs:76` — after `finish_query`, the tail asserts only that the override is spent. It does not assert that the kill ran in its own tab (`send_kill`) and left the Activity tab intact, which the doc comment promises and the verbatim-error AC relies on.

Covered and sound: read-only without override refused (no confirm, no run); override sent once with `allow_write=true` and spent; permission error surfaced verbatim; non-read-only sends `allow_write=false`.



