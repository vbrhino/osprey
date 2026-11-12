# A-17 — Confirm dialog shows what runs

You implement card A-17 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-17-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Code-read: the dialog shows the first 10 lines and names only the first write (`src/ui/run_gate.rs:9,156`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. To simulate a
dropped or half-open connection, put a small local TCP proxy (a thread with two sockets) in front of 14330 or
16379 inside the test and kill it. Reference probes of the reviewer (read them, do not copy blindly):
`/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/probe/src/`.
- Live and UAT: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/ui/run_gate.rs`, `src/sql/readonly.rs` (a fn listing every refusal), tests.

## Acceptance criteria
- [ ] test: a script with writes on lines 3 and 40 lists both
- [ ] the counts are shown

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
# A-17 review — architecture, round 2

Round-1 findings:
- Statement count missing — fixed in form (`statements_in`), but see new defect below.
- Counts per frame — fixed: computed once in `ConfirmDialog::new` (private field).
- `plural` helper — fixed: removed.
- `GO n` semantics undocumented — fixed: doc comment states "`GO 3` counts three".

Scope/threading: only `src/ui/run_gate.rs` changed; public signatures unchanged; `tokenize`/`TokenKind` are in the architecture.md lex API. fmt, clippy, tests clean.

New defect introduced by the fix:
- src/ui/run_gate.rs `statements_in` — statements are counted only as `;`-separated runs. architecture.md (SQL section) says T-SQL needs no `;` between statements, and `readonly.rs` handles that via statement-start detection. So a script `SELECT 1\nUPDATE a ...\nDELETE ...` with no `;` shows "statements: 1". The new test itself asserts `statements: 2` for a 41-line script of ~40 statements (the `dialog_shows_the_whole_script_and_its_counts` expectation encodes the undercount). The confirm dialog's count then understates what runs — the opposite of the card's purpose ("confirm what really runs"). Count by statement starts (same rule as the read-only classifier; reuse/expose it rather than a second splitter) or drop the statement count and say so on the card. Fix the test expectation accordingly.



