# Review brief Q-22 — facet: code-guidelines

You review ONE facet of card Q-22. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a Redis server's keys as a tree split on `:`, loaded lazily, so that I find keys in a big cache.

## Scope

- new `src/ui/key_tree.rs`, `src/ui/mod.rs`

## Out of scope

- the app (Q-23)

## Acceptance criteria

- [ ] `children(keys, "user:")` of `user:1`, `user:2:cart`, `user:2:prefs`, `order:9` → Key `1`, Folder `2` (prefix `user:2:`, count 2); folders first, then keys, each sorted
- [ ] `request(prefix)` returns `Scan` once per prefix until answered or failed (pending tracking like `Explorer::request`, tested); `apply` stores only an awaited answer
- [ ] `show`: the root lists `children(keys, "")`; a folder expands without a new scan when its prefix lies inside an already complete scan, else it scans its prefix; a key shows its type in weak text; a click on a key returns `Open(key)`; an incomplete scan shows `more keys exist — narrow the prefix`
- [ ] a filter box scans `<text>` as prefix on Enter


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
