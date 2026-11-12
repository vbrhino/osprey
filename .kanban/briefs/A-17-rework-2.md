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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# A-17 review — architecture, round 1

Scope: only `src/ui/run_gate.rs` changed; public signatures (`decide`, `ConfirmDialog`) untouched; no other module, Cargo.toml or mod.rs touched. Threading unaffected (pure UI draw). fmt/clippy clean, tests pass.

Findings:
- src/ui/run_gate.rs:~100 (`counts`) — shows lines + batches, but the card scope names "batch and statement counts"; no statement count exists — AC "the counts are shown" is only half met. Needs a statement count (e.g. from the lexer in `sql::lex`/`readonly`) without a new public API beyond what architecture.md lists, or an explicit decision to drop it.
- src/ui/run_gate.rs:~100,166 — `counts(&self.sql)` runs the full batch splitter every frame while the dialog is open; compute once in `ConfirmDialog::new` (private field) — a large script re-lexed at 60 fps in the UI thread.
- src/ui/run_gate.rs:~110 (`plural`) — string-matching on the noun ("batch" => "es") is a mini-abstraction for two nouns; inline the two format strings or write "lines: N, batches: M" and drop the helper.
- src/ui/run_gate.rs:~101 — `split_batches(...).len()` counts `GO n` repetitions and drops empty batches, so the number is "batches that run", not "batches in the script"; fine if intended, but undocumented in the doc comment.




### test-coverage
# A-17 review — test-coverage (r1)

Ran `cargo test -q`: 16 passed.

- src/ui/run_gate.rs:~395 (`dialog_shows_the_whole_script_and_its_counts`) — AC1 (writes on lines 3 and 40 both visible) is covered: UPDATE on line 3, DELETE on line 40, both asserted in the drawn text; would fail on a re-introduced line cut. OK.
- src/ui/run_gate.rs:~99 `counts` / `plural` — only the plural branch ("41 lines, 2 batches") is asserted. The singular branch (`1 line, 1 batch`) and the `es` vs `s` rule are untested; a bug such as "1 lines" or "2 batchs" in the singular/zero path passes. Add a pure-helper test (`counts("SELECT 1") == "1 line, 1 batch"`). The helpers are pure, so the UI exemption does not apply.
- src/ui/run_gate.rs:~99 `counts` — batch count comes from `split_batches`, which expands `GO n` repeats (and drops `GO 0`). No test pins whether the shown count means "batches in the text" or "batches that run". A `GO 3` script would show 3 batches for 1 block; behaviour unasserted either way.
- Same test asserts the 41-line / 2-batch string only via an exact match on one label; fine, but the dialog has no test that the counts label sits beside the script for the non-Write kinds (`Override`). Minor.




