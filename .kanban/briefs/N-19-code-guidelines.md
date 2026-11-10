# Review brief N-19 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# N-19 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/ui/app.rs`, `src/ui/connect.rs`).
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (209 passed, 3 ignored).
No new `#[allow(..)]`; `connect::validate` is still used by `profiles.rs`, so no dead code left after removing `ConnectForm`.

## Findings

- `src/ui/app.rs:222` (`show_connection`): `self.session.server.clone()` and `self.connected.clone()` run **every frame**. That allocates a `String` and a whole `Profile` (folder, name, host, user, …) on each repaint just to read them. Borrowing works: `self.session.server.as_deref()` and `self.connected.as_ref()`, with `connected.map_or(..)` and `if let Some(profile) = connected`. The closure only reads them, and `self.send` comes after the frame, so NLL ends both borrows first. I checked this compiles clean under clippy `-D warnings` on a scratch copy. It matters because it is the hot path the facet names: "borrow instead of clone, no needless `String` allocation on hot paths".
- `src/ui/app.rs:118` (`record`): `self.session.context.clone()` copies a `DbKey` (two `String`s) on every run, but `record_query` takes `&DbKey`. `self.session.context.as_ref()` with `record_query(key, ..)` compiles, because writing `self.store_error` afterwards is a disjoint field borrow. This one is not per frame, but it is the same rule.
- `src/ui/app.rs:150` (`connect`, minor, taste): `profile.clone()` clones the whole profile, then `profile.cfg` is moved out. Cloning only the cfg is enough, and so is building `cfg` first and keeping `profile` as `connected` with the password cleared. No rework needed for this one on its own.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
