# Review brief P-31 — facet: code-guidelines

You review ONE facet of card P-31. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the AI panel next to my editor, fed with the current tab's context, respecting each profile's local-only rule, so that AI help is one click away and never crosses the line I set.

## Scope

- `src/ui/app.rs`: AI thread, panel, settings window, enforcement, tests

## Out of scope

- HTTP providers, tool loop (later)

## Acceptance criteria

- [ ] the right side panel has two tabs: `History`, `AI`; a `Settings` button in the connection bar opens the settings window
- [ ] a request builds `ContextInput` from the active tab (SQL, selection, last error, its first result set, the catalog of the current database), `build`s, `prompt`s and sends `AiCommand::Run`
- [ ] a profile with `ai_local_only` lists only `local` providers; a request with a non-local provider on such a profile is refused before anything runs (tested)
- [ ] `include results` is passed through; without it the context holds no rows (tested by inspecting the prompt sent on the test channel)
- [ ] `Insert` inserts at the cursor, `Replace` replaces the editor text, `Run` replaces and runs through the normal gate
- [ ] the AI thread is shut down on exit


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
