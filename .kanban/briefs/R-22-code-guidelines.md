# Review brief R-22 — facet: code-guidelines

You review ONE facet of card R-22. You do not fix anything; you do not commit.

## The card
## Story

As a user of databases with thousands of tables, I want the object tree to stay smooth, so that a schema with 10 000 tables does not slow down every frame.

## Scope

- `src/ui/explorer.rs`

## Out of scope

- other trees

## Acceptance criteria

- [ ] `show` no longer clones nodes or removes and re-inserts map entries per frame (borrow instead; `src/ui/explorer.rs` ~224-231)
- [ ] a long object list under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing explorer tests pass unchanged
- [ ] `explorer_10k` p95 ≤ 4 ms (baseline 20,5 ms); report before/after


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

# R-22 review — code-guidelines, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code in the diff.

Findings (taste-level, none blocking):

- src/ui/explorer.rs `show_children` — `let mut ready = None; match … { Some(Ready(items)) => ready = Some(mem::take(items)) … }` assigns out of a match arm. A match that returns the value (`let ready = match … { … => Some(take(items)), … => { …; None } }`) reads more idiomatically. Minor.
- src/ui/explorer.rs `show_children_rows` (Objects, `show_starred`) — `Vec<&Item>` / `Vec<&TableRef>` is collected per frame only to index by row. Allocates a pointer vec every frame, O(n) filter pass per frame on a 10k list. Cheap compared to the old clone, and skipped when the filter is empty only in cost, not in work. Acceptable; a filter-empty fast path would index `items` directly. Minor.
- src/ui/explorer.rs `show_children_rows` — `tree_row_height(ui)` is computed for `Node::Databases`/`Schemas` arms that do not use it. Trivial cost; could move into the arms that call `show_rows`. Minor.

No clones left on the per-frame path, map entry is kept (no remove/insert), the `Node` is built once and borrowed. Test added for the scroll-to-last-row behaviour.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
