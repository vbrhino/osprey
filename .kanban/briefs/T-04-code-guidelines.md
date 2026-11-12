# Review brief T-04 — facet: code-guidelines

You review ONE facet of card T-04. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want a link to hold exactly the tree of its engine, so that a fourth engine never gets a Redis key tree by accident.

## Scope

- new `src/ui/tree.rs` `enum Tree { Objects(Explorer), Keys(KeyTree), Indices(IndexTree) }` with `new(kind)`, `reset`, `apply`, `explorer_mut`/`keys_mut`/`indices_mut`
- `Link.tree` replaces the three fields

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `conn_tree.rs` has no `Kind::` and no `caps()`
- [ ] `Kind` gains an exhaustive `tree()` match used by `Tree::new`
- [ ] a Redis link holds no `Explorer`
- [ ] existing tree tests pass with only their constructors edited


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
