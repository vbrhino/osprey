# Review brief V-02 — facet: code-guidelines

You review ONE facet of card V-02. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to see that a result was paused and load more or all with one click, so that the limit never hides data from me.

## Scope

- setting `Row limit` (default 100 000, 0 = none) in settings and store
- each SQL run starts with allowance = limit; `Paused` shows the bar `Paused at N rows — Load N more · Load all · Stop`
- Load more raises the allowance by the limit; Stop cancels; Load all goes through V-03 (until then: lifts the allowance after a plain confirm)

## Out of scope

- the count (V-03)

## Acceptance criteria

- [ ] test with a fake handle: `Paused` shows the bar with the formatted count; Load more raises the allowance by the limit; Stop raises cancel and the status reads `stopped at N rows`
- [ ] limit 0 starts with no allowance (unlimited); the setting survives a restart (store test)
- [ ] the export dialog notes `exports the N loaded rows` while paused (test)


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

# V-02 review — code-guidelines (round 1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all pass. No `#[allow]` added.

## Findings

1. `src/ui/app/paused.rs.bak:1` — stray backup committed (`git ls-files` tracks it). It is a stale copy of `paused.rs` that differs only at line 166 (`fetch_update` vs `try_update`), so it is dead code and misleading. Remove it from the branch.
2. `src/ui/app/paused.rs:129-156` — five `bool` flags (`more, all, stop, yes, no`) resolved by an `if / else if` chain. Prefer one `Option<BarAction>` enum set in the closure and a `match` on it. Brief asks for `match` over if-chains; also removes the impossible-state flags.
3. `src/ui/app/paused.rs:84` — `paused_rows(&mut self)` needs only `&self` (`pause_of`, `tabs.running` read). Needless `&mut` blocks borrowing from callers (e.g. `export.rs:103` has to call it before the menu closure).
4. `src/ui/app/paused.rs:57-59` and `74-80` — the "pause belongs to the current running query" check is written twice. Extract one helper.
5. `src/ui/app.rs:265,514` — `std::collections::BTreeMap` spelled inline twice; import it with the other `use` lines.
6. `src/ui/app/run.rs:381` — no blank line between `start_query`'s closing brace and the doc comment of `start_allowance` (neighbouring items are separated). Cosmetic; rustfmt does not enforce it.
7. `src/ui/app/paused.rs:41-51` — `format_count` allocates two `String`s per frame while the bar/menu is open. Not a hot path; low priority (could write straight into the label).

## Verdict
Finding 1 is a real defect (dead tracked file); the rest are small.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
