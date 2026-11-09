# Review brief M-10 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-10 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/editor.rs`. Public signatures match `architecture.md` (`sql_to_run`, `Editor { pub text, private selection }`, `new`, `show`). No new dependency, trait or generic. `impl Default` is the clippy `new_without_default` companion, not an extra abstraction. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (46 passed, 1 ignored).

## Findings

- `src/ui/editor.rs:44-49,60-61` — the `bool` from `consume_shortcut` is thrown away; `show` returns `Some(sql)` on **every frame** the buffer is non-blank, not only on Cmd/Ctrl+Enter. — Breaks the fixed contract `show(..) -> Option<String> // Some(sql) on Ctrl/Cmd+Enter`. M-13's `App` will treat each `Some` as a run request: one `Command::Execute` per repaint, a fresh `query_id` per frame (Session drops every earlier query's events), and the DB thread flooded with queries while the user types. Fix: `let run = ui.input_mut(|i| i.consume_shortcut(..));` and return `None` unless `run`. No test catches it, because `show` has none; the overseer's functional check must cover this criterion.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
