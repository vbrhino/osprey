# Review brief P-26 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
