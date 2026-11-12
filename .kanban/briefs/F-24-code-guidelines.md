# Review brief F-24 — facet: code-guidelines

You review ONE facet of card F-24. You do not fix anything; you do not commit.

## The card
## Story

As a DBA, I want to end a runaway session from the activity view after a clear confirmation, so that I can unblock others.

## Scope

- Activity row → Kill: dialog with session, login, host, open transactions, statement; Confirm sends `KILL <id>` through the gate

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] refused on a read-only profile without the single-use override (tested)
- [ ] never offered for the app's own session
- [ ] a permission error is shown verbatim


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

# F-24 review — code-guidelines (r2)

fmt, clippy -D warnings, cargo test: clean.

r1 findings:
- Unreachable Kill entry — fixed. Dispatch moved to view.rs before `follow_link`; `is_kill_entry` resolves the entry by label from the same `grid_links` the grid draws. New test clicks the menu in a free-query tab and checks the question names session, login, host, open tx, statement.
- Index arithmetic in follow.rs — fixed (removed; follow.rs back to original).
- String allocations in `target_of` — fixed (borrows `&str`; only `format!`/statement collect allocate).
- Double clone in `send_kill` — minor, unchanged, not a defect.

No new defects in the fix.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
