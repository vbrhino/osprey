# Review brief M-10 — facet: code-guidelines

You review ONE facet of card M-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to press Cmd/Ctrl+Enter to run the selected SQL or the whole buffer, so that I can run one statement out of a larger script.

## Scope

- `src/ui/editor.rs`: `sql_to_run`, `Editor`, tests for `sql_to_run`

## Out of scope

- syntax highlighting
- autocomplete
- multiple tabs

## Acceptance criteria

- [ ] no selection or an empty selection → the whole text, trimmed
- [ ] a selection → that text, trimmed; ranges are char indices, so a selection after multi-byte chars (`é`, `€`) returns the right slice
- [ ] a reversed range (start > end) is treated as the same selection
- [ ] a range past the end is clamped to the text
- [ ] Cmd/Ctrl+Enter makes `show` return `Some(sql)` and does not insert a newline; whitespace-only SQL returns `None` (checked by the overseer)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-10 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/editor.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green (46 passed, 1 ignored).

## Findings

- `src/ui/editor.rs:44-49` and `:60-61` — the `bool` from `consume_shortcut` is thrown away; `show` then returns `Some(sql)` on every frame whenever the buffer is non-blank, pressed or not. — Defect: a caller running the returned SQL would execute it every repaint. AC 5 (“Cmd/Ctrl+Enter makes `show` return `Some(sql)`”) is not met. Fix: `let run = ui.input_mut(|i| i.consume_shortcut(..));` and gate the result on it: `run.then(|| sql_to_run(..)).filter(|s| !s.is_empty()).map(str::to_owned)`. Keep the consume ahead of `TextEdit::show`, so the Enter never reaches the widget as a newline.
- `src/ui/editor.rs:60-61` — follows from the defect above: `sql_to_run(..)` plus `to_owned()` run on every frame, so a `String` is allocated per repaint. — This is the hot path the brief names. Once the shortcut gates the result, the allocation happens only on Cmd/Ctrl+Enter.
- `src/ui/editor.rs:6`, `:28` — `std::ops::Range` is written out in full twice. — Small: a `use std::ops::Range;` reads more cleanly. Not blocking.
- No test covers `show` returning `None` without the shortcut, which is why the defect got past green tests. — Pulling the decision into a pure helper, e.g. `fn requested_sql(pressed: bool, text, selection) -> Option<String>`, would make it unit-testable without egui.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
