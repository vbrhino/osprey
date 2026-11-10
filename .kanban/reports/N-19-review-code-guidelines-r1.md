# N-19 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/ui/app.rs`, `src/ui/connect.rs`).
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (209 passed, 3 ignored).
No new `#[allow(..)]`; `connect::validate` is still used by `profiles.rs`, so no dead code left after removing `ConnectForm`.

## Findings

- `src/ui/app.rs:222` (`show_connection`): `self.session.server.clone()` and `self.connected.clone()` run **every frame**. That allocates a `String` and a whole `Profile` (folder, name, host, user, …) on each repaint just to read them. Borrowing works: `self.session.server.as_deref()` and `self.connected.as_ref()`, with `connected.map_or(..)` and `if let Some(profile) = connected`. The closure only reads them, and `self.send` comes after the frame, so NLL ends both borrows first. I checked this compiles clean under clippy `-D warnings` on a scratch copy. It matters because it is the hot path the facet names: "borrow instead of clone, no needless `String` allocation on hot paths".
- `src/ui/app.rs:118` (`record`): `self.session.context.clone()` copies a `DbKey` (two `String`s) on every run, but `record_query` takes `&DbKey`. `self.session.context.as_ref()` with `record_query(key, ..)` compiles, because writing `self.store_error` afterwards is a disjoint field borrow. This one is not per frame, but it is the same rule.
- `src/ui/app.rs:150` (`connect`, minor, taste): `profile.clone()` clones the whole profile, then `profile.cfg` is moved out. Cloning only the cfg is enough, and so is building `cfg` first and keeping `profile` as `connected` with the password cleared. No rework needed for this one on its own.

VERDICT: rework
KANBAN-DONE N-19
