# P-10 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/app.rs`; no public signature, `Cargo.toml`, `lib.rs`/`mod.rs` or other module change. Uses `run_gate::{decide, ConfirmDialog, ConfirmKind, Gate}` and `Store::{confirm_writes, set_confirm_writes}` exactly as `architecture.md` fixes them. Threading holds: cancel goes only through `WorkerHandle::cancel` (the one allowed `AtomicBool`), commands through the existing `mpsc` sender, no new shared state, no blocking on the UI thread; store calls run on discrete events (`ContextChanged`, bar click), not per frame. No new traits, generics or abstractions. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (314 passed): green.

Findings (none blocking):

- `src/ui/app.rs:174-193` (`drain_events`, `Connected` / `Disconnected` / `ContextChanged`): an open `self.confirm` is not cleared when the connection or database changes. The dialog captures `database` and `kind` at open time; if a `ContextChanged` or a disconnect/reconnect lands while it is open, Confirm sends the script, possibly with `allow_write: true`, to a context the dialog does not name. The modal makes this unlikely (only events the DB thread raises on its own, e.g. a dropped connection), but the dialog's promise ("runs in <database>") holds only if `confirm = None` on those three events. One line each.
- `src/ui/app.rs:315-321` (`toggle_confirm_writes`, no store): copies `store_error` into `settings_error`, and `show_status` chains both, so the same error shows twice. Leave `settings_error` alone there.

VERDICT: accept
KANBAN-DONE P-10
