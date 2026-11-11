# Q-13 review — architecture (r1)

Scope checked: `git diff build...HEAD` (1 commit, 0e734de). Files touched: `src/ui/link.rs` (new), `src/ui/mod.rs` (+`pub mod link;`), `src/ui/app.rs`, `src/ui/app/**`. Nothing else changed: no other module, no `Cargo.toml`, no `lib.rs`.
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: clean. `cargo test -q`: 751 passed, 5 ignored (lib), 43 ignored (live), 2 passed. No test `fn` was added, removed or renamed in the diff.

Against `architecture.md` § ui/link.rs:
- `Backend { Sql(WorkerHandle) }`: the card says Sql only. `Kv` is Q-23.
- `Link` fields match the spec except `profile: Option<Profile>`, which the card's AC allows, and `keys: KeyTree`, which is missing. KeyTree is Q-22, so leaving it out is right.
- `events(&self) -> &Receiver<Event>` and `cancel_flag(&self) -> &Arc<AtomicBool>` match the spec exactly.
- The app reaches the worker only through `link.events()` (app.rs:304), `link.cancel_flag()` (run.rs:340) and `match &self.link.backend` (run.rs:325, app.rs:979). Tests do the same (tests/run.rs:301).
- No new traits, generics or constructors. Threading is unchanged: `try_recv` still runs each frame, the channels are still `std::sync::mpsc`, and the DB thread still owns the client.

## Findings

- src/ui/link.rs:26-28 — The doc on `profile` says "None while the connection was not made from a stored profile". That is wrong. `connect` (connection.rs:37-42) always sets `Some`, including for a profile that was never saved; in that case the profile is there with `id: None`, which `tab_profile_id` maps to `NO_PROFILE`. `profile` is None only while no connection is open or after a connect fails. This matters because Q-15/Q-16 will build "which link is open" on this field and could read the doc as "unsaved profile ⇒ None". Fix: "None while no connection is open."

VERDICT: accept
KANBAN-DONE Q-13
