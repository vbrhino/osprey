# Review brief Y-44 — facet: code-guidelines

You review ONE facet of card Y-44. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing an index, I want nested fields summarised and the meta columns hidden when they say nothing, so that the grid shows the document fields.

## Scope

- an array of objects shows as `2 lines` (the field's last path segment, singular/plural by count) in weak text; an object as `{3 fields}`; arrays of scalars as `a, b, c` cut at 60 chars
- `_index` shown only when the hits come from more than one index; `_score` only when the query has a scoring clause (search box text or a `match`); `_id` stays, weak, at the far right
- dates of a `date` field shown as `YYYY-MM-DD HH:MM` (UTC suffix `Z` dropped, tooltip the raw value)

## Out of scope

- the document pane (Y-45)

## Acceptance criteria

- [ ] live: `shop-orders-2026` match_all shows no `_index`/`_score`, `lines` as `2 lines` style text, `_id` last
- [ ] live: searching `paid` shows `_score`; searching `shop-orders*` (an alias over one index) still hides `_index`
- [ ] test: export and copy keep the raw JSON of `lines` (display only)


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
