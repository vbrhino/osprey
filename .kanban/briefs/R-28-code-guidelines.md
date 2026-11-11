# Review brief R-28 — facet: code-guidelines

You review ONE facet of card R-28. You do not fix anything; you do not commit.

## The card
## Story

As a screen-reader user and as a UI test, I want the lock, plug and caret glyphs announced by meaning, so that no node is named by a private-use character alone.

## Scope

- `src/ui/conn_tree.rs`, `src/ui/index_tree.rs`, `src/ui/key_tree.rs`, `src/ui/explorer.rs`: glyph-only labels

## Out of scope

- visual change

## Acceptance criteria

- [ ] a helper `ui::theme::icon_label(ui, icon, name)` shows the glyph with accessible name and hover text `name` (`Read only`, `Connected`, `Expand`/`Collapse` or what the glyph means)
- [ ] a kittest test walks the AccessKit tree of an app with an open profile tree and finds no node whose label is only private-use characters (U+E000–U+F8FF), buttons or labels
- [ ] row labels that start with an icon keep their text (`\u{e476} shop-orders-2026` may stay; only glyph-only nodes change)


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
