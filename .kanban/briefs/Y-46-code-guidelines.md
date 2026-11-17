# Review brief Y-46 — facet: code-guidelines

You review ONE facet of card Y-46. You do not fix anything; you do not commit.

## The card
## Story

As a user who returns to the same index, I want the columns, filters and sort I chose kept, so that the index opens the way I left it.

## Scope

- a store migration (next number): `index_views (server_name, index_name, view_json, updated_at)`, PK (server, index)
- the index tab saves hidden/ordered columns, filters and sort on change (debounced 1 s); opening the index restores them
- `Reset view` in the tab's menu deletes the row and opens the default

## Out of scope

- sharing views
- views for SQL tables

## Acceptance criteria

- [ ] store test: a view round-trips; the migration on a file of the previous version keeps its rows
- [ ] kittest: hide `customer_id`, filter `status = paid`, close and reopen the index: both are back
- [ ] kittest: `Reset view` shows every column and no filter
- [ ] a store write that fails does not stop the tab (said where favourites say theirs)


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
