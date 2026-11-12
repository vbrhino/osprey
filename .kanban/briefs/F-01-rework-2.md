# F-01 — Diagnostic library: bundled read-only scripts in the palette

You implement card F-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Build the diagnostic library of the section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`. Source facts: Microsoft Learn, `understand-resolve-blocking` and Activity Monitor pages.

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
`src/diag/*`, `src/lib.rs`, `diagnostics/**`, `src/ui/palette.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] header parsed (title, engine, needs, delta-key); a test runs `Kind::check_read_only` on every bundled script and fails on any that is refused
- [ ] choosing `Diagnostics: Activity` opens a tab bound to the active profile titled `Activity` and runs it; on a read-only profile it runs without override
- [ ] activity: session, login, host, program, database, status, command, wait type, wait ms, blocked by, CPU, reads, open tx, statement text, `is_me` (from `sys.dm_exec_sessions`, `sys.dm_exec_requests`, `sys.dm_exec_sql_text`); a `WAITFOR DELAY` in a second session appears (live test on 14330)
- [ ] blocking: head blockers first, waiters indented in a `chain` column (recursive CTE over `blocking_session_id`, sleeping head blockers via `sys.dm_exec_input_buffer`); live test with a held `UPDATE` in a second session
- [ ] a permission error shows `needs <needs>` from the header; a user `.sql` in `<data dir>/diagnostics/mssql/` appears without restart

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
# F-01 review — architecture (r1)

Scope checked: `git diff build...HEAD` (3 commits). Files touched stay inside the brief's boundaries (`src/diag/*`, `src/lib.rs`, `diagnostics/**`, `src/ui/palette.rs`, `src/ui/app/**`, `tests/live.rs`); no `Cargo.toml` change. `architecture.md` fixes no `diag` signatures, so the public surface (`Diagnostic`, `parse`, `load`, `user_dir`, `explain_failure`, `Palette::set_diagnostics`, `PaletteAction::Diagnostic`) is judged on need: each is used. Run goes through the normal gate (`App::run`), no new threads or channels, DB thread still owns the client. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green.

## Findings

- `src/diag/mod.rs:8-18` + `:43-73` — `BUNDLED` drops the engine directory (`diagnostics/mssql/…` becomes just `"activity"`), and `parse` falls back to the caller's `engine` when no `engine:` header line is found. With `Kind::Redis`/`Kind::Elastic` the marker is `#`, so the `-- …` header of the mssql scripts is never read and both scripts come back as Redis/ES diagnostics titled `activity`/`blocking`. `load(Kind::Redis, None)` therefore returns two T-SQL scripts. — It breaks `load`'s documented contract ("the scripts of `engine`") and the architecture's per-engine library (`diagnostics/<engine>/`, Redis/ES scripts are the next cards). Today only `Caps::palette == false` for Redis/ES hides it; the first Redis diagnostic card would list T-SQL in the Redis palette and send it to Redis. Fix: carry the `Kind` in each `BUNDLED` entry (`(Kind::Mssql, "activity", include_str!(…))`) and filter on it in `load`; add the missing case to the existing test (`load(Kind::Redis, None)` is empty).
- `src/diag/mod.rs:91-94` — `user_dir()` hard-codes `ProjectDirs::from("", "", "mssql-ui")` a second time; `store/db.rs:140` owns the same root privately. — Two sources of truth for `<data dir>`; a rename or test override of one leaves diagnostics looking elsewhere than the store. Minor: derive both from one helper (out of this card's boundaries, so note for the store owner or accept as is).
- `src/ui/app/diag.rs:29-32` + `src/ui/palette.rs:49-50` — `PaletteAction::Diagnostic` carries the title and `open_diagnostic` re-resolves it with `find` by title. A user script whose title equals a bundled one (or another user script) is listed twice and both rows open the first match. — Minor; acceptable for now, but the identity should be the file (engine + name), not the display title, once user scripts are common.

Not findings: file reads in `diag::load` happen on the UI thread only on Ctrl+P and on a choice — the same discrete-user-action rule `architecture.md` grants the store (§ Threads, line 59), never per frame. `explain_failure` re-parsing the running tab's text on `QueryFailed` matches "a permission error names the header's `needs`" without adding state.




### test-coverage
# F-01 review — test-coverage, round 1

Scope: `git diff build...HEAD`. `cargo test -q`: all green (live tests ignored, not run).

## Findings

- `src/diag/mod.rs:79` (`load`) — no test that the palette lists only the active engine's scripts; this gap hides a real bug. `BUNDLED` is not keyed by engine. `load(Kind::Redis, None)` parses the mssql scripts with marker `#`. Their first line `-- title: …` ends the header at once, so the `engine:` line is never read. `parse` then returns `Some` with title `activity` / `blocking`. Result: a Redis or Elastic tab's palette lists `Diagnostics: activity` and `Diagnostics: blocking`, and choosing one sends T-SQL to Redis/ES. The AC requires "palette entries … for the active engine". Needed: a test that `load(Kind::Redis, None)` and `load(Kind::Elastic, None)` return nothing. Ideally also an app-level test that Ctrl+P on a Redis tab lists no `Diagnostics:` row. Both fail today.
- `tests/live.rs` `activity_lists_a_waiting_session_and_marks_its_own` — only `session`, `wait_type`, `command`, `statement_text` and `is_me` are checked. Many AC columns are never named: login, host, program, database, status, wait ms, blocked by, CPU, reads, open tx. `value()` panics only for a column the test asks for, so dropping or renaming any of these passes. Fix: assert the full column-name list of the result.
- `src/ui/app.rs:826` / `src/ui/app/tests/diag.rs` — "appears without restart" is tested only at `diag::load`. Nothing checks that the palette reloads its titles on every Ctrl+P. If `set_diagnostics` moved to startup or first open, every test still passes. Fix: an app test that opens the palette, drops a script into the user dir, reopens it and finds the new row. This needs the user dir to be injectable (see next finding).
- `src/ui/app/diag.rs:17,29` — the app tests read the developer's real `<data dir>/diagnostics` through `diag::user_dir()`. They are not hermetic: a local user script whose title matches `diag activ` and sorts first, or a broken one, changes or breaks `choosing_activity_…`. Making the dir injectable fixes this and the previous finding.
- `src/diag/mod.rs:22` — only code 300 is tested. A typo in 297 or 229 goes unnoticed, and the permission message then loses its `needs …` prefix. Fix: one assertion per code, e.g. a table-driven case in `only_a_permission_error_names_what_the_script_needs`.
- `src/diag/mod.rs:44` — the documented fallback "a missing title is the file name" is never tested. Every fixture has a `title:` line. A user script without a header would then show under an empty or wrong title, and nothing fails.

## Covered adequately

- check_read_only on every bundled script
- header field parsing, including the body/`needs:` decoy
- engine-mismatch exclusion
- palette → tab title, profile, `allow_write=false`, no confirm on a read-only profile
- the `needs` prefix, end to end through `drain_events`
- the blocking chain: indentation, sleeping head first with input-buffer text, `blocked_by`



