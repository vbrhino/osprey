# Q-23 — App: Redis connections

You implement card Q-23 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-23-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire Redis profiles into the app as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md` (section Redis).

## Constraints
- `src/ui/app.rs` is the struct, `new`/`with_worker`, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing (move, don't add, there).
- Commit after every step that builds, so a timeout keeps the progress.
- `run_gate::decide` takes SQL; add a sibling `pub fn decide_kv(script: &str, read_only, override_on, confirm_writes) -> Gate`
  in `src/ui/run_gate.rs` that classifies each line with `kv::command::parse_line` + `kv::readonly::check_read_only`
  (an unparsable line counts as a write). Tested like `decide`.

## Boundaries
`src/ui/link.rs`, `src/ui/app/**`, `src/ui/conn_tree.rs`, `src/ui/run_gate.rs`.

## Acceptance criteria
- [ ] connecting a Redis profile spawns `kv::worker` (injected spawner in tests) and sends `KvCommand::Connect(KvConfig::from_conn(..))`; a bad database index shows the error in the tree
- [ ] Run in a tab bound to a Redis profile sends `KvCommand::Execute` through the same run gate (the classifier for `decide` is `kv::readonly` on each line: a refused line on a read-only profile opens the override dialog; confirm-before-write as for SQL) — tested
- [ ] the tree shows the key tree under an open Redis profile; `Open(key)` → `tabs.open_key(p, key)` with `view_command(key, type)` and runs it
- [ ] Explain, the AI request buttons, completion and Ctrl+P are disabled for Redis tabs
- [ ] history records Redis commands under the Redis `DbKey`
- [ ] a live check by the overseer: connect to 127.0.0.1:16379, browse, open a hash key, run `GET` and refuse `SET` on a read-only profile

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

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "Q-23: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Q-23 review — architecture (r1)

Scope judged: `git diff build...HEAD` (68a457b..60bcb50). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (845 passed).

Threading holds: `kv::worker` is spawned through an injected `spawn_kv: Box<dyn FnMut() -> KvHandle>`, the UI only does non-blocking `mpsc::Sender::send`, the Redis thread owns the client, `on_exit` sends `KvCommand::Shutdown`. `Backend` stays an enum (no datasource trait), as architecture.md requires.

## Findings

- `src/ui/run_gate.rs:85-127` — new `pub fn decide_kv` copies the whole branch structure of `decide` (read-only → override → confirm-writes) and adds `kv_reason`, a copy of `gate_reason`. — architecture.md: "`ui::run_gate::decide` is the one pure function behind both dialogs" and the card: "the classifier for `decide` is `kv::readonly` on each line". The classifier should change, not the gate. Two copies of the security gate will drift: the next rule added to `decide` (e.g. P-09 follow-up) silently skips Redis. Fix: one private `decide_with(script, classify: fn(&str) -> Result<(), Refused>, read_only, override_on, confirm_writes)`; `decide` passes `sql::readonly::check_read_only`, the Redis caller passes `check_kv_script`. Also: `run_gate.rs` is P-09's file, not in this card's list; that edit is justified by the AC, but should stay this thin.
- `src/ui/app.rs:749-760` (`show_search`) — no Redis check: Ctrl+P on a Redis tab still opens the palette (over an empty catalog). AC "Ctrl+P disabled for Redis tabs" is not implemented; the test `src/ui/app/tests/redis.rs:298-319` passes only because an egui `Window` draws nothing on its first (sizing) frame, so it would pass with no gate at all. — Out-of-scope feature reachable in the UI, and a vacuous test hides it. Fix: `if self.tab_is_kv() { return; }` before `palette.open()`, and assert `!app.palette`-open state (or run two frames) in the test.
- `src/ui/app.rs:159-161, 583-588`, `src/ui/app/panels.rs:117-130` — `App.key_kinds: HashMap<i64, HashMap<String,String>>` mirrors the key→TYPE data `KeyTree` already holds from the same `KeysScanned` event. — Two owners of one fact; the copy is not cleared in `close_link` (only on the next `Connected`) and can disagree with the tree after a re-scan. Prefer reading the kind from `link.keys` (a small accessor on `KeyTree`, Q-22's file) or carrying it in the open action; if the fixed `KeyTreeAction::Open(String)` must stay, at least clear `key_kinds` in `close_link`.
- `src/ui/conn_tree.rs:82-88, 101` — public surface beyond the fixed interface: new `TreeAction::Kv { profile_id, command }` and a new `failed: &HashMap<i64, String>` parameter on `show_tree`. — Both serve ACs (scan requests must reach the link; "bad database index shows the error in the tree"), so acceptable, but architecture.md's fixed `TreeAction` list must be updated by the overseer, or later cards will code against a stale contract.
- `src/ui/app/panels.rs:268-274` and `src/ui/app/run.rs:186-189` — Explain on a Redis tab is refused twice (editor action intercepted in `show_query_pane`, and again in the explain entry point). — Redundant path; keep the one in `run.rs` (covers every caller: palette, menu, editor) and drop the interception in `panels.rs`.
- `src/ui/app/connection.rs:262-290` — `send_to` silently drops any SQL `Command` sent to a Kv link and `send_kv` drops any `KvCommand` sent to a Sql link; callers then branch on `link.is_kv()` in 7 places (`connection.rs:228,240`, `run.rs:163,186,334`, …). — A misrouted command now disappears without a trace (e.g. `Command::UseDatabase` from `view.rs:244`, `LoadCatalog` from `panels.rs:225` on a Redis link); a tab waiting on such a reply would hang. Low risk today (those paths are not reachable for Redis), but a `debug_assert!`/log on the mismatched arm costs nothing and keeps the invariant visible.





### test-coverage
# Q-23 review — test-coverage, round 1

Scope: `git diff build...HEAD` (68a457b..60bcb50). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (845 passed).

## Findings

1. `src/ui/app/tests/redis.rs:278-319` (Ctrl+P part) — the assertion cannot fail; the behaviour it claims to test is missing. `show_search` (`src/ui/app.rs:749`) has no Redis guard, so Ctrl+P opens the palette on a Redis tab. The test passes only because egui draws a new `Window` invisibly on its first frame (sizing pass), so the hint is never in that frame's shapes. Probe in a scratch copy: same setup, Ctrl+P frame, then one empty frame → `"table, view, procedure…"` is drawn. AC 4 ("Ctrl+P disabled for Redis tabs") is unmet and its test hides that. Fix: guard `show_search` on `tab_is_kv()`, assert on a second frame (or on palette state), and check that the same two-frame assertion does show the hint on a SQL tab so it can fail.

2. `src/ui/app/panels.rs:255-265` — completion off for Redis (`objects = &[]`) and the editor's Explain button interception have no test. The Explain test calls `app.explain` directly, so it covers only the guard in `run.rs:186`; dropping the `panels.rs` branch, or feeding `cached_objects` to a Redis editor, breaks nothing. AC 4 lists completion and the Explain button explicitly.

3. `src/ui/app/connection.rs:227` — `disconnect_link` on a Redis link (`KvCommand::Disconnect`) is untested. `send_to` silently drops SQL commands on a Kv link (`Backend::Kv(_) => false`), so routing a Redis disconnect through the SQL path would leave the Redis connection open with no error. One test: open Redis, disconnect, assert `KvCommand::Disconnect` on the fake thread and no link left.

4. `src/ui/app/run.rs:465-476` — cancel on a Redis tab is untested (scope: "connect, run, cancel"). Nothing asserts that cancelling a running Redis query sets the `KvHandle.cancel` flag. A wrong `Backend::Kv` arm in `Link::cancel_flag` would pass every test.

5. `src/ui/app/tests/redis.rs:224` — the comment says a key whose kind was never filed falls back to `TYPE`; the test checks only the filed `hash` case. `open_key_tab` (`panels.rs:119`) with no `key_kinds` entry (e.g. after a reconnect cleared them) is unexercised. Add an `OpenKey` for an unscanned key and assert the `TYPE` script, or drop the claim from the comment.

6. `src/ui/app.rs:474-490, 563` — reconnect state reset for Redis (`link.keys.reset()`, `key_kinds.remove`, `connect_error.remove`) and `ScanFailed` routing to the key tree are untested. A stale `connect_error` line staying under a profile after a later successful connect would go unnoticed. Low priority. One test (bad index → fix profile → connect → error line gone) covers the most visible case.

## Tests checked, no finding
- `a_redis_profile_opens_on_a_redis_thread_with_its_settings`, `a_bad_database_index_is_said_in_the_tree`: AC 1, both catch real routing/validation bugs.
- `a_redis_run_goes_to_the_redis_thread_and_into_the_log`: run routing + history under the Redis `DbKey` (AC 2, AC 5).
- `a_redis_write_on_a_read_only_connection_asks_before_the_override`, `a_redis_write_on_a_confirming_database_asks`, `run_gate.rs` `kv_*` unit tests: gate wiring and line-by-line classification, including an unparsable line counting as a write.
- `the_key_tree_lists_keys_and_a_click_opens_one_with_its_command`: scan → tree → `OpenKey` → `HGETALL` (AC 3).
- AI panel part of `explain_the_ai_and_the_search_are_off_for_a_redis_tab`: valid.



