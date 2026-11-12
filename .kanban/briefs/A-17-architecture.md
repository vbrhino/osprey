# Review brief A-17 — facet: architecture

You review ONE facet of card A-17. You do not fix anything; you do not commit.

## The card
## Story

As a user confirming a write, I want to see every write in the script, so that I confirm what really runs.

## Scope

- the confirm dialog shows the full script scrollable, or a list of every refused statement with line numbers, plus batch and statement counts

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: a script with writes on lines 3 and 40 lists both
- [ ] the counts are shown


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

# A-17 review — architecture, round 2

Round-1 findings:
- Statement count missing — fixed in form (`statements_in`), but see new defect below.
- Counts per frame — fixed: computed once in `ConfirmDialog::new` (private field).
- `plural` helper — fixed: removed.
- `GO n` semantics undocumented — fixed: doc comment states "`GO 3` counts three".

Scope/threading: only `src/ui/run_gate.rs` changed; public signatures unchanged; `tokenize`/`TokenKind` are in the architecture.md lex API. fmt, clippy, tests clean.

New defect introduced by the fix:
- src/ui/run_gate.rs `statements_in` — statements are counted only as `;`-separated runs. architecture.md (SQL section) says T-SQL needs no `;` between statements, and `readonly.rs` handles that via statement-start detection. So a script `SELECT 1\nUPDATE a ...\nDELETE ...` with no `;` shows "statements: 1". The new test itself asserts `statements: 2` for a 41-line script of ~40 statements (the `dialog_shows_the_whole_script_and_its_counts` expectation encodes the undercount). The confirm dialog's count then understates what runs — the opposite of the card's purpose ("confirm what really runs"). Count by statement starts (same rule as the read-only classifier; reuse/expose it rather than a second splitter) or drop the statement count and say so on the card. Fix the test expectation accordingly.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
