# P-26 implement r1

## Changed

`src/ai/tasks.rs` only (+318, commit `18de845`, branch `kanban/P-26`, not pushed).

Public items exactly as in `.kanban/architecture.md`, nothing beyond them:

- `Task { Ask(String), Explain, Optimize, Format, FixError }` (`Clone, Debug, PartialEq`).
- `prompt(task, context)` — `ROLE` line, `## Rules` (three fixed: T-SQL for SQL Server; every SQL the
  user should run in a ```sql block; only tables/columns of the Schema section, say so when something
  is missing instead of inventing it — plus the read-only rule when `context.read_only`), then
  `context.render()`, then `## Task` with the task text. Blank line between sections; the context
  section is skipped whole when `render()` is empty.
- Task texts: Ask → the user's text verbatim; Explain → the SQL section, or the Selection section when
  there is one, step by step in run order, no SQL block needed; Optimize → faster equivalent + reason,
  results identical; Format → uppercase keywords, one clause per line, nothing else changed;
  FixError → fix the SQL for the error of the Last error section.
- `sql_blocks(answer)` — line scan. A fence line is ≥3 backticks after leading whitespace; its tag is
  the trimmed rest. A tagless fence closes the open block; `sql` (any case) or no tag opens one that
  counts, any other tag opens one that is dropped. Blocks are trimmed, in order, empty ones left out;
  an unclosed final block is closed at end of input (streamed answers).

## Tests

8 in `#[cfg(test)] mod tests`, each naming the bug it catches: whole-prompt golden (role, rules,
database, schema, SQL, task, order, question verbatim); read-only rule present only on a read-only
connection; each task carrying its own instruction; ```sql + untagged blocks trimmed and in order with
prose between them; other tags dropped and ```SQL / ````sql accepted; unclosed final block counts;
indented fence still opens a block; empty block left out.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean; clippy `Finished dev profile`, no warnings; lib `370 passed;
0 failed; 3 ignored` (8 in `ai::tasks`), integration `2 passed`, live tests `43 ignored`. No 1433
connection made.

## Mutation check (each made to fail, then reverted)

read-only rule never added → 2 fail · `Explain` arm handed the `Optimize` text → task test fails ·
untagged blocks dropped → order test fails · tag matched case-sensitively → tag test fails ·
unclosed block ignored → streaming test fails · fence read only at column 0 → 2 fail · empty block
kept → empty test fails · block not trimmed → 5 fail.

## Decisions not fixed by the design — flag if the review wants them different

- The read-only rule is emitted **only when `context.read_only`**, not as a standing rule: on a
  writable connection it would make the model refuse writes the user asked for.
- A fence with **any other tag** opens a block that is discarded, rather than ending the block before
  it: a model that answers "```json … ```" then continues with SQL is still read correctly.
- Tag match is strict: `sql` in any case, or no tag. `tsql`, `plsql`, `mysql` are not taken as SQL.
- A longer fence run (````sql) opens a block and a shorter one closes it; CommonMark would ask the
  closing run to be at least as long as the opening one. Not worth the state here.
- `Task::Ask` text is placed in the task section verbatim — not fenced, not escaped.

KANBAN-DONE P-26
