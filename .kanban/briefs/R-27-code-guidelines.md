# Review brief R-27 — facet: code-guidelines

You review ONE facet of card R-27. You do not fix anything; you do not commit.

## The card
## Story

As a user of a Redis or Elasticsearch connection, I want no Explain button and no empty database picker, so that the screen only offers what works.

## Scope

- `src/ui/app/**` (editor bar, connection bar)
- `src/ui/index_tree.rs`

## Out of scope

- new features

## Acceptance criteria

- [ ] the Explain button is not shown on a tab whose link kind has `caps().explain == false` (Redis, Elasticsearch); still shown for SQL Server (tested)
- [ ] the connection bar's database picker is not shown when `caps().databases == false`; for Elasticsearch the bar shows the default index as weak text when set (tested)
- [ ] the index tree's doc count is the number of top-level documents (`GET /_cat/count/<index>?format=json` per listed index, in the same ListIndices round), not Lucene docs including nested ones (tested with a fake response)
- [ ] an index or alias name the tree truncates keeps its full name as hover text and as accessible label (tested: the label of the `shop-orders-2026` row contains the full name)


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
