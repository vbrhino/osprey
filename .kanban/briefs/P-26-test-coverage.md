# Review brief P-26 — facet: test-coverage

You review ONE facet of card P-26. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Ask, Explain, Optimize, Format and Fix to send clear instructions and to get SQL back that the app can insert or run.

## Scope

- `src/ai/tasks.rs`: `Task`, `prompt`, `sql_blocks`, tests

## Out of scope

- running (P-27)

## Acceptance criteria

- [ ] `prompt` = fixed rules (SQL Server T-SQL; answer runnable SQL in ```sql blocks; use only tables and columns from the schema section, say so when something is missing; on a read-only connection never propose writes unless asked) + `context.render()` + a task section
- [ ] task texts: Ask → the user's text; Explain → explain the SQL (or selection) step by step, no SQL block needed; Optimize → a faster equivalent with the reason, keep results identical; Format → the same SQL formatted (uppercase keywords, one clause per line), nothing else changed; FixError → fix the SQL for the last error
- [ ] `sql_blocks` returns ```sql and untagged ``` blocks in order, trimmed, not other languages; an unclosed final block counts (streamed answers)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
