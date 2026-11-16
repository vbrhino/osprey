# Review brief Y-29 — facet: architecture

You review ONE facet of card Y-29. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a Preferences menu next to File with the tree options and the text size, so that I set up Osprey my way in one place and keep it across restarts.

## Scope

- menu `Preferences` right of `File`: `Tree` ▸ `Grouped view` / `Filtered view` (Y-25 setting), `Sticky path`, `Row counts`, `Recent` (checkboxes); `Text size` ▸ `Compact` / `Normal` / `Big`; separator; `All settings…` opens the existing Settings window
- every choice applies at once and is saved in `app_settings`

## Out of scope

- a separate preferences window
- themes/colours

## Acceptance criteria

- [ ] store test: each preference round-trips; missing values read the defaults (grouped, sticky on, row counts on, recent on, normal)
- [ ] kittest: `Preferences` ▸ `Tree` ▸ `Filtered view` switches every tree, the same as the context menu (one setting, both places show it checked)
- [ ] kittest: `Row counts` off → no count text at table rows; `Recent` off → no `Recent` branch; `Sticky path` off → no bar
- [ ] kittest: `Text size` ▸ `Big` makes the body and monospace text larger and `Compact` smaller and tighter (item spacing and indent), and tree rows still line up with the virtualisation (a long list scrolls to its last row)
- [ ] app test: a restart (new App on the same store) comes up with the saved choices
- [ ] `All settings…` opens the same window the gear button opens


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
