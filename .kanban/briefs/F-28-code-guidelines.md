# Review brief F-28 — facet: code-guidelines

You review ONE facet of card F-28. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want an index's settings, mapping, aliases and size in one view, so that I understand an index without five requests.

## Scope

- index tab → Details: settings (shards, replicas, refresh), mapping as field table (type, analyzer, index, doc_values, dotted multi-fields), aliases with filters, docs and store size

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] nested and multi-fields show with dotted paths (fixture)
- [ ] sizes human-readable
- [ ] works on a read-only profile; live test on 19200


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
