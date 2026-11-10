# Review brief N-20 — facet: architecture

You review ONE facet of card N-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the object tree on the left and my query log on the right of the editor, wired to the server and the store, so that I browse, star, load and re-run without typing.

## Scope

- `src/ui/app.rs`: explorer and history panels, event routing, actions, tests

## Out of scope

- new features beyond the two panels

## Acceptance criteria

- [ ] events go to `explorer.apply` first; only events it does not consume reach the session
- [ ] on `Connected`: `explorer.reset()` and the `Databases` request is sent; on `Disconnected`: `reset()`
- [ ] on `ContextChanged`: the history panel reloads for the new key with its filter (limit 500), and favorites reload with `favorite_tables(server_name)`
- [ ] explorer actions: `Send(cmd)` → worker; `InsertSql(sql)` → `editor.set_text`; `ToggleFavorite` → `set_favorite_table` for `DbKey { server_name, database }` then favorites reload
- [ ] history actions: `Load` → editor; `Run` → editor + run; `SetFavorite`/`Delete` → store, then reload; `FilterChanged` → reload
- [ ] a `UseFailed` shows in the status line in red
- [ ] left `SidePanel` (resizable, default 260 px) explorer, right `SidePanel` (resizable, default 320 px) history, both only while connected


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
