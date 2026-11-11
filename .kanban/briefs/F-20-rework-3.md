# F-20 — Search everywhere incl. source text

You implement card F-20 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-20-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Uses the three-part catalog pattern in `src/db/catalog.rs`.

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
`src/db/catalog.rs`, `src/ui/palette.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] a string inside a proc body finds the proc (live test)
- [ ] results stream per database; cancel stops the rest
- [ ] each match shows database.schema.object and kind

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# F-20 review — test-coverage (round 2, re-review)

`cargo test -q` passes (1201 + others). Round-1 findings:

1. `find_ignoring_case` / OpenHit path — mostly fixed: unit test covers case, first occurrence (char index with `é`), absent, empty; `opening_a_hit_asks_for_its_definition_and_stops_the_search` covers the Definition command, `definition_find` set and cleared, search ended; `reveal_puts_the_cursor_at_the_character` covers the editor side. **Residual:** nothing ties the two halves. src/ui/app/panels.rs:~362-368 (`tab.editor.reveal(index)` after `set_text`) is not asserted: delete the call, or pass the wrong index, and every test still passes. The app test checks only `editor.text` and `definition_find == None`. Add an assertion that the editor holds the reveal target (e.g. a `#[cfg(test)]`/`pub(crate)` accessor on `Editor::reveal`) equal to the index of `needle` in the arriving text, in `opening_a_hit_asks_for_its_definition_and_stops_the_search`. This is the card's "opens the definition at the match".
2. Streaming / failure / stale ids — fixed (`everywhere_hits_stream_in_a_failure_is_told_and_a_stale_answer_is_dropped`: hits accumulate across databases, `b: denied` shown, stale id dropped after a restart, nothing asked after last db). Profile-id mismatch still untested; non-blocking.
3. Scope fallback — fixed (current database without "All databases"; "All" before the tree is listed shows the notice). "No database at all → nothing sent" untested; non-blocking.
4. Live test — fixed (column hit with `column`, view and function kinds). Multi-database live check absent; non-blocking, unit test covers per-database streaming.
5. Palette — fixed (Esc → `CancelSearch`, empty/no-hit Enter → nothing, search keeps the palette open, scope flag reaches `Search`, click → `OpenHit`, column/name labels, `HIT_LIMIT` cap and notice). Cancel *button* click untested; non-blocking (same action as Esc).
6. `search_query` / `catalog::search` mapping — unchanged, was already judged acceptable.

No new defects from the fix commit's tests.




