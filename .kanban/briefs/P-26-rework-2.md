# P-26 — AI tasks: prompts and SQL blocks

You implement card P-26 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-26-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ai/tasks.rs` as in `.kanban/architecture.md`.

## Boundaries
Only `src/ai/tasks.rs`.

## Acceptance criteria
- [ ] `prompt` = fixed rules (SQL Server T-SQL; answer runnable SQL in ```sql blocks; use only tables and columns from the schema section, say so when something is missing; on a read-only connection never propose writes unless asked) + `context.render()` + a task section
- [ ] task texts: Ask → the user's text; Explain → explain the SQL (or selection) step by step, no SQL block needed; Optimize → a faster equivalent with the reason, keep results identical; Format → the same SQL formatted (uppercase keywords, one clause per line), nothing else changed; FixError → fix the SQL for the last error
- [ ] `sql_blocks` returns ```sql and untagged ``` blocks in order, trimmed, not other languages; an unclosed final block counts (streamed answers)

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
# P-26 review — test-coverage, round 1

Ran `cargo test -q tasks`: 8 pass.

Covered and sound: full Ask prompt (role, rules, context, task order and exact text), read-only rule on/off, sql/untagged/other-language/case/longer fence/indented fence, trim, order, unclosed final block, empty block.

## Findings

- src/ai/tasks.rs:~230 (`every_task_carries_its_own_instruction`) — Optimize asserts only `contains("faster")`. The AC requires "keep results identical" and "with the reason". Dropping `Its results must stay identical.` or `say why` passes. Assert the identical-results clause and the reason.
- src/ai/tasks.rs:~230 — Format asserts only `contains("one clause per line")`. AC requires uppercase keywords and "nothing else changed". Dropping either passes. Assert `uppercase keywords` and `Change nothing else`.
- src/ai/tasks.rs:~230 — Explain asserts only `starts_with("Explain the SQL")`. AC requires: selection variant (`Selection section`), step by step, and no SQL block needed. Each can vanish unnoticed. Assert the selection mention and the "no SQL block" clause.
- src/ai/tasks.rs:~230 — the test checks one loose substring per task, so it catches a swapped arm but not a weakened instruction. Prefer asserting the full `task_of` text per task (as the Ask test does for the whole prompt), or at least every AC clause.
- src/ai/tasks.rs (`sql_blocks` tests) — no test for an unclosed final non-SQL block (e.g. a streamed ```` ```json ```` still open) yielding nothing. The `close` guard for `sql == false` on the end-of-input path is only covered via closed fences. Minor; one line to add.
- src/ai/tasks.rs (`prompt`) — the `!context.is_empty()` branch (empty render) is untested. Only matters if `render()` can return empty; if not, remove the branch rather than test it.

## Verdict

Findings 1–3 are real gaps against explicit AC clauses (task texts), so the test would not fail if those behaviours broke.




