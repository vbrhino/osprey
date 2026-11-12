# F-17 — Query parameters and Paste with binds

You implement card F-17 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-17-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Editor helpers (removes "parameters" from deferred scope).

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
`src/sql/` (pure), `src/ui/editor.rs`, `src/ui/app/**`.

## Acceptance criteria
- [ ] `?` inside a string is not a parameter (tested with the lexer)
- [ ] a Hibernate snippet with three binds becomes one runnable statement (tested)
- [ ] NULL and dates typed correctly; the gate checks the final text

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

### code-guidelines
# F-17 review — code-guidelines (round 1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean. No `#[allow]`.

## Findings

- src/sql/params.rs:91-98 — `binds[&(position + 1)]` panics (HashMap `Index`) when the log has enough binds but not the positions, e.g. binds `[2]` and `[3]` for two `?`, or a duplicate/gap. The guard at :84 only compares counts. Pasted user text must not panic the UI thread; use `binds.get(..).ok_or_else(|| format!("no bind for parameter {}", position + 1))?`.
- src/sql/params.rs:222-224 — dead code: `DECLARE` already sets `in_declare = true` in the arm at :192, so this trailing `if` never changes anything. Delete.
- src/sql/params.rs:108 — span offsets computed via `as_ptr() as usize - sql.as_ptr() as usize` pointer arithmetic. Fragile (breaks if tokens ever stop borrowing from `sql`) and non-idiomatic. Track a running offset while iterating tokens, or add a `span` to `Token` in lex.rs.
- src/sql/params.rs:59-74 — five-arm `if let / else if` chain with a `continue` arm; clearer as a `match` on a small line-classification enum, or a `match` with guards. Taste-level, but it is the pattern the brief names.
- src/sql/params.rs:28 — `found.key.clone()` per placeholder only to feed the `HashSet`; `seen: HashSet<&str>` borrowing from a collected `Vec` avoids the allocation. Minor.
- src/sql/params.rs:194-211 / 16-19 — the keyword lists (`PROC/PROCEDURE/FUNCTION`, `STATEMENT_WORDS` membership) are re-scanned with `eq_ignore_ascii_case` in two places (`starts_arguments`, `declared_variables`); a small `is_statement_word(&str)` helper removes the duplication.




