# Review brief Q-05 — facet: architecture

You review ONE facet of card Q-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to pick the kind (SQL Server, Redis) and the pill colour of a profile in its form, so that each connection is recognisable at a glance.

## Scope

- `src/ui/profiles.rs`: `environment_color` palette, `profile_color`, `ProfileForm`, `FormAction`
- the existing `ProfileManager` uses `ProfileForm` for its edit form

## Out of scope

- the connections tree (Q-16) and removing the manager window (Q-17)
- connecting to Redis (Q-23)

## Acceptance criteria

- [ ] `environment_color`: local `#8a8f98`, dev `#3fb950`, tst `#e3b341`, acc `#f0883e`, prod `#f85149`
- [ ] `profile_color` returns the profile's colour when set, else the environment colour (tested both ways)
- [ ] the form has a Kind selector (SQL Server / Redis); switching kind on a new profile changes a port still at the other kind's default (1433 ↔ 6379) and leaves a typed port alone (tested on the pure helper behind it)
- [ ] the form has a colour picker with a `Default` button that clears the colour; the pill preview next to it shows the result
- [ ] for Redis the labels read `Database index` and `User (ACL, optional)`; `Trust certificate` and `Encrypt` stay (they mean TLS)
- [ ] Save validates as before; for Redis a database that is not empty or a number 0–15 is refused with a message (tested)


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
