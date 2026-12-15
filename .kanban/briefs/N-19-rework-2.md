# N-19 — App: connect through profiles, environment bar, record history

You implement card N-19 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-19-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire the stores and the connection manager into `src/ui/app.rs` as in `.kanban/architecture.md`
(section **Window layout**, top bar and the not-connected window), and remove `ConnectForm`.

## Constraints
- App state gains: `store: Store`, `profiles: ProfileManager`, `connected: Option<Profile>` (password
  emptied), `store_error: Option<String>`. Keep the existing worker, session, editor, grid code.
- Store and keychain calls only in reaction to an action or a run, never per frame.
- `now_ms` from `std::time::SystemTime::now()` in one private fn.
- Tests: on test channels (as now) with `Store::open_in_memory()`: a run with a context records history, a
  run without one does not; `Connect(profile)` sends `Command::Connect` with `read_only` kept (keychain:
  use a profile with `id: None`, which skips the keychain and uses an empty password — say so in the code).

## Pointers
- `src/ui/app.rs` (current), `src/ui/profiles.rs`, `src/store/*.rs`, `src/ui/connect.rs`.

## Boundaries
`src/ui/app.rs`, and in `src/ui/connect.rs` only the removal of `ConnectForm`.

## Acceptance criteria
- [ ] start: `Store::open_default()`; on failure an in-memory store and a red status `history and profiles are not saved: <error>`
- [ ] not connected: the `Connections` window with the `ProfileManager` instead of the old form
- [ ] `Connect(profile)`: the password from `secrets::password(id)` (`None` → empty), `Command::Connect` with the profile's `cfg` (including `read_only`); a keychain error shows via `set_error` and sends nothing
- [ ] `Save`: `save_profile`, then `set_password(id, pw)` when `Some`, then the list reloads; `Delete`: `delete_profile` + `delete_password`, list reloads; errors via `set_error`
- [ ] connected: a top bar filled with `environment_color` of the connected profile showing `folder / name · env`, a `READ ONLY` badge when read-only, the server line and `Disconnect`
- [ ] every query started records `(session.context, sql)` with `record_query` before it is sent; no context yet → not recorded
- [ ] connect failures still show in the manager (`set_error`)
- [ ] the password never appears in any status text or log (the connected profile is kept with an empty password)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# N-19 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/ui/app.rs`, `src/ui/connect.rs`).
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (209 passed, 3 ignored).
No new `#[allow(..)]`; `connect::validate` is still used by `profiles.rs`, so no dead code left after removing `ConnectForm`.

## Findings

- `src/ui/app.rs:222` (`show_connection`): `self.session.server.clone()` and `self.connected.clone()` run **every frame**. That allocates a `String` and a whole `Profile` (folder, name, host, user, …) on each repaint just to read them. Borrowing works: `self.session.server.as_deref()` and `self.connected.as_ref()`, with `connected.map_or(..)` and `if let Some(profile) = connected`. The closure only reads them, and `self.send` comes after the frame, so NLL ends both borrows first. I checked this compiles clean under clippy `-D warnings` on a scratch copy. It matters because it is the hot path the facet names: "borrow instead of clone, no needless `String` allocation on hot paths".
- `src/ui/app.rs:118` (`record`): `self.session.context.clone()` copies a `DbKey` (two `String`s) on every run, but `record_query` takes `&DbKey`. `self.session.context.as_ref()` with `record_query(key, ..)` compiles, because writing `self.store_error` afterwards is a disjoint field borrow. This one is not per frame, but it is the same rule.
- `src/ui/app.rs:150` (`connect`, minor, taste): `profile.clone()` clones the whole profile, then `profile.cfg` is moved out. Cloning only the cfg is enough, and so is building `cfg` first and keeping `profile` as `connected` with the password cleared. No rework needed for this one on its own.




### test-coverage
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




