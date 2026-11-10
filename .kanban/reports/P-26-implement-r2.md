# P-26 implement r2

## Changed

`src/ai/tasks.rs` only (+67 / −22, commit `7c14038`, branch `kanban/P-26`, not pushed).

**Test-coverage findings 1–4** — `every_task_carries_its_own_instruction` no longer checks one loose
substring per task; it asserts the whole text of each non-Ask task with `assert_eq!`, so every AC
clause is pinned: Explain → SQL section *or Selection section*, step by step in run order, *no SQL
block needed*; Optimize → faster equivalent, *say why*, *results must stay identical*; Format →
*uppercase keywords*, one clause per line, *change nothing else*; FixError → the *Last error* section.

**Finding 5** — new `an_unclosed_block_of_another_language_yields_nothing`: a streamed
`` ```json `` without a closing fence still yields nothing (covers the `sql == false` guard on the
end-of-input path).

**Finding 6** — new `prompt_of_an_empty_context_holds_rules_and_task_only`: golden of a prompt over a
context that renders empty (unconnected session, empty editor). The `!context.is_empty()` branch is
kept, not removed: `AiContext::render()` does return `""` (P-25 `render_omits_empty_sections`), and
without the branch the prompt carries a double blank line before `## Task`.

**Code-guidelines minor 1** — the `sql_blocks` loop is one `match (open.take(), tag)`: closing,
content and opening in four arms, no `open.is_some()` test followed by `open.take()`. Behaviour
unchanged — all r1 tests pass untouched; one comment says why arm order carries the meaning (an empty
tag closes a block, opens an untagged one where none is open).

**Code-guidelines minor 2** — the blank-line-before-`## Task` note: covered by the new empty-context
test rather than changed; with a context the blank line comes from `render()`'s trailing newline.

Tests 8 → 10.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean; clippy `Finished dev profile`, no warnings; lib `372 passed;
0 failed; 3 ignored` (10 in `ai::tasks`), integration `2 passed`, live tests `43 ignored`. No 1433
connection made.

## Mutation check (each made to fail, then reverted)

`No SQL block is needed.` dropped → task test fails · `Its results must stay identical.` dropped →
fails · `uppercase keywords` dropped → 2 fail · `the Selection section` dropped → fails · empty-render
branch removed → empty-context test fails · `close` without the `sql` guard → 2 fail · every tag taken
as SQL (`sql: true`) → 2 fail.

## Left open

Nothing blocking. Architecture review had no actionable finding; both code-guidelines findings were
cosmetic and are addressed. The r1 decisions still stand (read-only rule only on a read-only
connection; other-tagged fences open a discarded block; strict `sql`/untagged tag match; longer fence
runs closed by a shorter one).

KANBAN-DONE P-26
