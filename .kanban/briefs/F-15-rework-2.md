# F-15 — STATISTICS IO/TIME summary

You implement card F-15 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-15-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Editor helpers (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/sql/` (pure parser), `src/db/worker.rs` (info messages), `src/ui/app/**`, `src/ui/editor.rs`.

## Acceptance criteria
- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`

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
# F-15 review — architecture, round 1

Checked: `git diff build...HEAD` (one commit, c41c3e4). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.
Threading holds: the DB thread collects `Info` messages and sends one `Event::Messages` over the existing mpsc uplink; the UI only parses and draws. No `Cargo.toml`, `lib.rs` or other-module change beyond the new `sql::statistics` and `ui::app::messages` modules and their `mod` lines.

## Findings

- src/ui/app/messages.rs:11-18, src/ui/app/run.rs:390-398, src/db/worker.rs:1033-1060 — `STATISTICS OFF` is a text suffix on the script, so it runs only if every batch succeeds. A failed or cancelled batch `break`s out of the batch loop and the suffix is never sent. The session keeps `STATISTICS IO, TIME ON`, so the next run with the toggle off still gets statistics messages. That breaks "toggle off sends no SET" in effect and leaks session state. The worker already has the right mechanism: the plan request is turned on before the batches and turned off after them, also after a failure (`Plans::request()` on/off at worker.rs ~1010-1075). Put the statistics `ON`/`OFF` there, driven by a flag on the `Execute` path, instead of splicing `GO`-separated SQL in the UI. Why it matters: the DB thread owns session state, and the UI should not emulate it with string concatenation.
- src/ui/app/run.rs:390-398 — `with_statistics` is an `if/else if` chain with the Elastic `with_profile` branch. It works only because the two kinds are mutually exclusive. It also replaces `sql` after `session_set.apply(&sql)` and `record`, so history and the `SET` tracker see the unwrapped text. This is fine today, but the three-way choice on kind is easy to break. It disappears if the first finding is fixed in the worker.
- src/db/worker.rs:1166-1176, 1180-1182 — `Collected` is introduced to carry `xml`, `messages` and `bytes`. The `bytes` field and the `MESSAGES_LIMIT` (1 MiB) cap are not in the card. They are small and defensible, but `Collected` and the cap add a new abstraction for a card that only needs a `Vec<String>`. Optional: drop the cap, or keep it and name it in the card.
- src/ui/app/view.rs:243-245, src/db/worker.rs:1103-1114 — every query now returns `Event::Messages` and a Messages tab for any `PRINT` or info message, with the toggle off. The card names only the IO/Time summary. Raw-message availability is an acceptance criterion, so this is acceptable. Note it as scope growth, not a defect.

## Not findings

- `ResultsTab::Messages` and the `set_of`/`slot_index` arms are consistent with the existing `Plan`/`Details` arms.
- `parse_statistics`, `StatsSummary` and `TableIo` are plain structs and free functions, with no trait or generic. `.kanban/architecture.md` lists no signatures for this card, so none can be violated.
- The gate test change (tests/gate.rs:123-127) is needed because the editor bar now draws for MSSQL without a connection.





### test-coverage
# F-15 review — test-coverage (r1)

Ran `cargo test -q`: green. Findings:

1. src/ui/app/tests/messages.rs:22 — "toggle off sends no SET" is asserted only for the default state on a fresh app. Missing: toggle on + non-MSSQL kind (`statistics = io_time && kind == Mssql` in run.rs) must send the plain script, and toggle switched back off after being on. A bug dropping the `Kind::Mssql` guard (SET sent to Elastic/other) passes every test. Add a test with `io_time = true` on a non-MSSQL connection.
2. src/ui/app/tests/messages.rs:47 — AC "raw messages stay available" is asserted only for the German case (`messages.len() == 1`). The English path (statistics parsed) never asserts `tab.messages` still holds the raw lines; a bug that stores only the parsed summary / clears lines when parsed passes. Assert `messages` after the English event too.
3. src/ui/app/messages.rs:24 (`file_messages`) — no test for a message event on a non-active tab (`on_screen` false must not switch `app.tab`), nor for an unknown `query_id` (silently dropped). Removing the `on_screen` check hijacks the user's current tab and nothing fails.
4. src/ui/tabs.rs:363 — `tab.messages.clear()` on a new run is untested. Without it, a second run shows stale statistics; add a test: Messages event, rerun, assert empty and tab slot gone.
5. src/ui/app/view.rs:246 — Messages tab slot only appears when `messages` non-empty; the slot list is pure-ish logic with no test (tab absent when empty, present with raw non-English messages so the fallback is reachable).
6. src/sql/statistics.rs:93 — parser edge cases untested: multiple statements (several `Execution Times` accumulate: sum, not last); a table message lacking `physical reads`/`read-ahead reads` (the `unwrap_or(0)` branches — older servers); table name with quote/`#temp`/`Worktable`; `Table '...'` with missing `Scan count` returning no row; a message with only "parse and compile time" yielding `None` vs `Some`. The parse-and-compile exclusion is covered only incidentally inside the join test.
7. src/sql/statistics.rs:122 — `non_english_messages_give_nothing` and the mixed case: English table message + German time line (partial parse) is not covered; the contract "fall back to raw when not understood" is only checked for fully German input.
8. src/db/worker.rs:1169 — `Collected::push_message` byte cap (`MESSAGES_LIMIT`) is untested (cap reached drops later messages; boundary `<=`). Pure and trivially testable. Also the worker emitting `Event::Messages` only when non-empty, and before the end event, has no test (may need a server; at least the `Collected` unit).
9. src/ui/app/tests/gate.rs:126 — existing assertion weakened (`texts(..).is_empty()` "no connection: no bar" replaced by "no OVERRIDE label"). The no-bar guarantee is no longer checked; if the weakening was needed because the IO/Time checkbox draws without a connection, that is a defect in view.rs (toggle shown while no link) hidden by the test change. Restore the original assertion or justify.
10. src/ui/app/messages.rs:17 — `with_statistics` tested only via a prefix/suffix check in the run test; no check that the script body is passed intact between the wrappers (e.g. exact equality `"SET ...ON\nGO\nSELECT 2\nGO\nSET ... OFF"`), and none that a script already ending in a line comment (`-- x`) still terminates correctly (`\nGO` starts on a new line, so fine, but unasserted).



