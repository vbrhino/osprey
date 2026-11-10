# Review brief N-02 — facet: code-guidelines

You review ONE facet of card N-02. You do not fix anything; you do not commit.

## The card
## Story

As a user whose Cmd+Enter belongs to Karabiner, I want Ctrl+Enter and a Run button to run my SQL, and other panes to be able to load SQL into the editor, so that running a query never depends on a single shortcut.

## Scope

- `src/ui/editor.rs`: shortcut, Run button, `set_text`, hint text, tests

## Out of scope

- Cmd+Enter (must no longer run)
- syntax highlighting
- any other file

## Acceptance criteria

- [ ] Ctrl+Enter (the physical Control key, also on macOS) returns `Some(sql_to_run(..))`; Cmd+Enter does not
- [ ] a `Run` button above the editor returns the same `Some(sql)` when clicked
- [ ] a blank buffer runs nothing (both ways)
- [ ] `set_text` replaces the buffer and clears the remembered selection, so the next run sends the whole new text
- [ ] an empty editor shows the hint `SQL — Ctrl+Enter or Run`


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
