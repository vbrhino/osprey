# Review brief Q-17 — facet: code-guidelines

You review ONE facet of card Q-17. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to switch between connections and databases from one tree, so that I never go through a connections dialog.

## Scope

- `src/ui/app/**`: left panel = `conn_tree::show_tree`, profile form as modal, tab dots, database selector in the bar

## Out of scope

- Redis (Q-23)

## Acceptance criteria

- [ ] the connection manager window is gone; the left panel always shows the tree (also with no connection open)
- [ ] tree actions: Connect opens the link; NewQuery opens a tab bound to the profile (connecting if needed); Edit/New/Duplicate open `ProfileForm`; Delete asks for confirmation and closes its link; Disconnect closes the link (all tested on the action handler)
- [ ] `TreeAction::Explorer` goes to that profile's link (an OpenTable opens the table tab bound to that profile)
- [ ] tab titles start with a dot in their profile's colour; a tab with no profile shows a weak dot
- [ ] the connection bar's database becomes a ComboBox of that link's databases; choosing one sends `UseDatabase` on that link
- [ ] Ctrl+T opens a new tab bound to the active tab's profile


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
