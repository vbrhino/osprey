# Review brief N-19 — facet: architecture

You review ONE facet of card N-19. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to connect by picking a saved profile, see its environment and read-only state in a coloured bar, and have every query recorded for its database, so that the app is my daily connection manager.

## Scope

- `src/ui/app.rs`: store, profile manager, keychain, environment bar, history recording, tests
- `src/ui/connect.rs`: remove `ConnectForm` and its tests (keep `validate` and its tests)

## Out of scope

- explorer and history panel (N-20)

## Acceptance criteria

- [ ] start: `Store::open_default()`; on failure an in-memory store and a red status `history and profiles are not saved: <error>`
- [ ] not connected: the `Connections` window with the `ProfileManager` instead of the old form
- [ ] `Connect(profile)`: the password from `secrets::password(id)` (`None` → empty), `Command::Connect` with the profile's `cfg` (including `read_only`); a keychain error shows via `set_error` and sends nothing
- [ ] `Save`: `save_profile`, then `set_password(id, pw)` when `Some`, then the list reloads; `Delete`: `delete_profile` + `delete_password`, list reloads; errors via `set_error`
- [ ] connected: a top bar filled with `environment_color` of the connected profile showing `folder / name · env`, a `READ ONLY` badge when read-only, the server line and `Disconnect`
- [ ] every query started records `(session.context, sql)` with `record_query` before it is sent; no context yet → not recorded
- [ ] connect failures still show in the manager (`set_error`)
- [ ] the password never appears in any status text or log (the connected profile is kept with an empty password)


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
