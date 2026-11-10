# Review brief N-02 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
