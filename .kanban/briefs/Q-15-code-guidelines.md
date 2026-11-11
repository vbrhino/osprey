# Review brief Q-15 — facet: code-guidelines

You review ONE facet of card Q-15. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to keep several connections open and switch between them by switching tabs, so that I move between databases without reconnecting.

## Scope

- `src/ui/app.rs` + `src/ui/app/**`: `links: Vec<Link>` keyed by profile id, active link = active tab's

## Out of scope

- the tree UI (Q-16, Q-17)
- Redis (Q-23)

## Acceptance criteria

- [ ] connecting profile B while A is open keeps A open; each has its own worker (tests spawn fakes through an injected spawner `Box<dyn FnMut() -> WorkerHandle>` in `with_worker`)
- [ ] `drain_events` drains every link; rows of B's query land in B's tab while A's query runs (tested)
- [ ] the connection bar, history, favorites, confirm-writes, catalog, completion, palette and AI context follow the active tab's link (tested: switching tabs switches the history list)
- [ ] Run in a tab bound to a profile that is not open connects it first and runs when `Connected` arrives (tested)
- [ ] the confirm and override dialogs remember the profile id and send to that link only (tested: switching tabs while the dialog is open still sends to the original link)
- [ ] Disconnect closes only the active link; its tabs keep their results (`Tabs::disconnected`)
- [ ] on exit every link's worker is shut down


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
