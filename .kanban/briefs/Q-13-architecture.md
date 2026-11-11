# Review brief Q-13 — facet: architecture

You review ONE facet of card Q-13. You do not fix anything; you do not commit.

## The card
## Story

As an implementer of the multi-connection cards, I want everything that belongs to one open connection in one struct, so that the app can hold several.

## Scope

- new `src/ui/link.rs` (`Link`, `Backend` with only `Sql` for now), `src/ui/mod.rs`
- `src/ui/app.rs` + `src/ui/app/**`: `App.link: Link` replaces the moved fields

## Out of scope

- several links (Q-15)
- Backend::Kv (Q-23)
- any behaviour change

## Acceptance criteria

- [ ] `App` no longer has the fields `worker`, `session`, `explorer`, `favorites`, `confirm_writes`, `catalog`, `catalog_pending`, `override_on`, `cancelling`, `connected`; `App.link: Link` holds them (`connected` becomes `link.profile: Option<Profile>` for this card)
- [ ] a move: no new behaviour, the same tests pass by name and count; test helpers reach the fields through `app.link`
- [ ] `Link::events()` and `cancel_flag()` exist and the app reads the worker only through them or `link.backend`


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
