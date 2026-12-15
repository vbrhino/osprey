# Review brief N-19 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# N-19 review — test-coverage — r1

Scope: `git diff build...HEAD` (e23fdf2). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (209 passed).

## Findings

- `src/ui/app.rs:894` `saving_a_profile_writes_its_row_to_the_store`, `:911` `deleting_a_profile_removes_its_row_from_the_store` — assert only store rows, never the manager's list. Deleting `self.reload_profiles()` from `save`/`delete` (and from `with_worker`, the startup load) keeps every test green. AC "then the list reloads" untested. Fix: assert the profile name appears in / disappears from `connection_texts(&mut app)`; add one test that a profile already in the store is listed on a fresh `App`.
- `src/ui/app.rs:130-151` `connect` — the AC path (saved profile, `id: Some`) is never exercised; the only connect test uses `id: None`, a branch the AC does not name. Untested: password taken from `secrets::password(id)`, `Ok(None)` → empty, keychain `Err` → `set_error` and **no** `Command::Connect`. A bug that sends on keychain error, or ignores the keychain password, passes. Seam exists: `keyring-core` 1.0.1 (pulled in by keyring 4.2.0) has `mock` store with `set_default_store` + `MockCredential::set_error`; or pass the secret lookup into `App` as a function.
- `src/ui/app.rs:154-189` `save`/`delete` keychain halves — `set_password(id, pw)` when `Some`, `delete_password` on delete, and their errors via `set_error`: no test (both tests pass `password: None`). Same seam as above. Also the store-error branches (`save_profile`/`delete_profile` `Err`, `store: None` → `store_error`) have no test.
- `src/ui/app.rs:226-237` / `:350` — environment colour of the bar untested: neither that the frame uses `environment_color(profile.environment)` nor `bar_text` (pure helper, not exempt). Inverting `bar_text`'s branch (white on yellow Test, black on red Production) or filling with `panel_fill` passes. Fix: test `bar_text` on `environment_color` of each `Environment` (dark text on Test/Acceptance, light on Production/Dev), or extract the bar colour choice as a pure fn and test it.
- `src/ui/app.rs:872` `the_bar_names_the_connected_profile_and_its_read_only_state` — only the read-only, non-empty-folder case. A bug that always draws `READ ONLY` passes (the badge's whole point is to be absent on a writable connection); `profile_label`'s empty-folder branch (`name · env`, no leading ` / `) untested; server line and `Disconnect` not asserted though the drawn texts are already collected. Fix: second case `read_only: false`, folder `""` → assert `"example · acc"` present, no `"READ ONLY"`, server text present.
- `src/ui/app.rs:332-339` `open_store` / `:308-312` `show_status` — AC 1 (fallback to in-memory store + red `history and profiles are not saved: <error>`) untested; `open_store` calls `Store::open_default()` with no seam, so neither the fallback nor the message text is checked. Fix: take the opener as a parameter (`open_store(Store::open_default)`) and test with a failing opener: store is `Some`, message starts with `history and profiles are not saved: `.
- `src/ui/app.rs:117-124` `record` — a `record_query` failure setting `store_error` (`history is not saved: …`) is untested. Low; same class as above.
- `src/ui/app.rs:88-101` `drain_events` — `ConnectFailed`/`Disconnected` clearing `connected`, and `Disconnected` clearing the manager error, untested. A stale `connected` after a failed attempt is invisible today (bar hidden while `server` is `None`), so low; the `Disconnected` → error cleared half is the one a user would see (old failure shown on the reopened list).
- Password AC (`never in any status text or log`) — covered only for `app.connected` by the `id: None` test; no test that a keychain password reaching `Command::Connect` stays out of `app.connected`, because no test has a non-empty password reach the worker. Folded into the keychain finding above: once mocked, assert the sent cfg carries the keychain password and `app.connected` an empty one.

Tests that catch a real bug: `a_run_records_the_query_for_its_database`, `a_run_without_a_context_records_nothing`, `a_connect_failure_shows_in_the_manager_and_a_connect_clears_it`, `connecting_a_profile_sends_its_configuration_and_keeps_no_password` (catches read_only/host loss and password kept). Removed `ConnectForm` tests: correctly gone with the type; `validate` tests kept.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
