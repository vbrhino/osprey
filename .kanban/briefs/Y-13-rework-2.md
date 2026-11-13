# Y-13 — ES search match: markers that survive keyword fields

You implement card Y-13 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-13-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Functional review of Y-08 (UAT `finding_paid_orders_of_one_customer_without_a_query`, search `Gent` on
`shop-customers`): the `match` column is NULL on every row and the `city` cell is not accented.

## Cause (verified by the overseer with curl against ES 9.5 on 127.0.0.1:19200)
Elasticsearch drops C0 control characters used as highlight tags: on a `keyword` field (`city`) both
`\u0001` and `\u0002` vanish (`'Gent'`), on a `text` field the pre tag vanishes (`'Klant\x02 1'`).
`match_cell` in `src/es/reply.rs` skips a fragment without `MATCH_START`, so the hit gets no match.
Private-use characters survive on both field types: `\ue000Gent\ue001`, `\ue000Klant\ue001 1`.

## Constraints
- `MATCH_START` = `'\u{E000}'`, `MATCH_END` = `'\u{E001}'` in `src/model/result.rs`; every use follows
  the constants (request tags, the `marks` detection in `src/es/reply.rs` that now also looks for the
  literal `\u0001` escape: make it look for the escapes of the new constants, `\ue000`, case-insensitive
  for the hex, and the raw char).
- A data value that itself contains U+E000/U+E001 must not corrupt the grid: strip those two chars from
  cell text outside the match column (cheap; private-use chars in business data are rare).
- Tests that hard-code `\u{1}`/`\u{2}` use the constants.

## Boundaries
`src/model/result.rs` constants, `src/es/reply.rs`, `src/es/index_query.rs`, tests (unit and
`tests/live_es.rs`). Nothing else.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Acceptance criteria
- [ ] live ES: searching a keyword field value (index with a keyword field `city` = `Gent`) gives a match cell `city: Gent` with `Gent` as the marked range
- [ ] live ES: searching a text field word gives a marked range around exactly that word
- [ ] test: a cell value containing U+E000 outside the match column shows without it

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
# Y-13 review r1 — test-coverage

cargo test -q: green. Live ES tests are `#[ignore]`, not run here.

## Findings
1. src/es/reply.rs:22-26 (`asks_marks`) — only the uppercase escape `` is tested (reply.rs ~567). The raw-char branch and the lowercase `` branch have no test. The `to_ascii_lowercase` handling is the new logic of this card; dropping it, or breaking the raw-char check, leaves every test green. Add two `shape` tests: body with raw U+E000 and body with `` each give a `match` column.
2. src/es/reply.rs:430-441 (`write_value`) — stripping is tested for a top-level string `_source` value only. Strings inside arrays/objects take the `other` branch (`{other}`), which keeps U+E000/U+E001; this is neither covered nor stripped. AC "a cell value containing U+E000 outside the match column shows without it" is only half proven for nested values. Either add a test (`_source: {"tags": ["a\u{E000}"]}`) and strip, or document scalar-only scope.
3. src/es/reply.rs:539-547 (`data_cells_drop_the_match_markers`) — asserts only `_source` col 3. Does not show the stripping is not applied to the `match` column itself in the same set (a hit with both marked highlight and marker-bearing data). A stripping regression that also hits the match cell would be caught only by other tests; low risk, optional.



