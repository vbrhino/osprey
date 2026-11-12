# F-18 — Syntax highlighting

You implement card F-18 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-18-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Editor helpers (removes syntax highlighting from deferred scope).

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
`src/ui/editor.rs`, `src/ui/theme.rs`, `examples/perf_frames.rs`.

## Acceptance criteria
- [ ] a 50 000-line script scrolls at 60 fps (perf_frames scenario ≤ 16 ms)
- [ ] a multi-line comment colours correctly when its start is off-screen (tested)
- [ ] matching bracket highlighted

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

### architecture
# F-18 review — architecture facet (r2)

fmt, clippy `-D warnings`, tests green. Only the three files changed; no new defect from the rework.

## r1 findings
1. Whole buffer lexed and laid out per text change — **not fixed.** Implementer notes (implement-r2 "Open") that `TextEdit` needs the full galley and typing in a 50 000-line script is "not measured or budgeted". Neither fallback of r1 was done: no windowed lexing, no `editor_type_50k` scenario in `examples/perf_frames.rs`. architecture.md:1281 ("visible lines only") stays unverified for edits. Fix (cheap): add an `editor_type_50k` scenario, or show the per-edit cost in budget and document the deviation.
2. Second lexer — fixed: `sql_spans` doc now says why `sql::lex::tokenize` cannot serve (drops comments, fails on unterminated input).
3. Bracket scan — fixed: `BRACKET_REACH` 20 000, `is_bracket` pre-check, `same/other` byte test before `counts`.
4. Magic width — fixed: `WRAPPED_BRACKET_WIDTH`, `WASH_RADIUS`. (`chars().count()` per wash stays; minor, no action.)




