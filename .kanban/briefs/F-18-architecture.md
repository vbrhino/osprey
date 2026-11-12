# Review brief F-18 — facet: architecture

You review ONE facet of card F-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want keywords, strings and comments coloured, so that scripts are readable.

## Scope

- SQL via the existing lexer, redis-cli lines, console request lines + JSON bodies; only visible lines laid out; colours from `ui::theme`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a 50 000-line script scrolls at 60 fps (perf_frames scenario ≤ 16 ms)
- [ ] a multi-line comment colours correctly when its start is off-screen (tested)
- [ ] matching bracket highlighted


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

# F-18 review — architecture facet (r2)

fmt, clippy `-D warnings`, tests green. Only the three files changed; no new defect from the rework.

## r1 findings
1. Whole buffer lexed and laid out per text change — **not fixed.** Implementer notes (implement-r2 "Open") that `TextEdit` needs the full galley and typing in a 50 000-line script is "not measured or budgeted". Neither fallback of r1 was done: no windowed lexing, no `editor_type_50k` scenario in `examples/perf_frames.rs`. architecture.md:1281 ("visible lines only") stays unverified for edits. Fix (cheap): add an `editor_type_50k` scenario, or show the per-edit cost in budget and document the deviation.
2. Second lexer — fixed: `sql_spans` doc now says why `sql::lex::tokenize` cannot serve (drops comments, fails on unterminated input).
3. Bracket scan — fixed: `BRACKET_REACH` 20 000, `is_bracket` pre-check, `same/other` byte test before `counts`.
4. Magic width — fixed: `WRAPPED_BRACKET_WIDTH`, `WASH_RADIUS`. (`chars().count()` per wash stays; minor, no action.)

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
