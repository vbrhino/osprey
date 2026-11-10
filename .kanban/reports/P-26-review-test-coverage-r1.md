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

VERDICT: rework

KANBAN-DONE P-26
