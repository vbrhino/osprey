# R-12 review — architecture, round 1

Checked: `git diff build...HEAD` (6 files, all inside scope). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (915 passed). `grep -rn misrouted src` empty. `open_connection`, `send_run`, `disconnect_link`, `on_exit` have no `match` on `Backend`/`Kind`. Threading unchanged (std mpsc, no blocking added).

## Findings

- src/ui/link.rs (`Backend::execute`) — returns `bool`; `architecture.md` fixes `pub fn execute(&self, query_id: u64, script: String, allow_write: bool);` (unit). Signature drift from the "exact signatures" rule. Needed to keep the stopped-thread path, but it is not what the spec says; either amend architecture.md or surface the failure another way. Low severity.
- src/ui/app/connection.rs `fail_unsupported` — `let Unsupported(message) = Unsupported(format!(..));` builds and immediately unwraps the type; `Unsupported` adds nothing here. Use a plain `format!` (or have the `Backend`/`send_*` paths return `Unsupported` for real). Cosmetic, but it is the only "Unsupported" use on the request path and looks like ceremony.
- src/ui/app/connection.rs:~287 (`send_to`, Kv arm) — non-Explain commands yield "SQL commands is not available on Redis" (plural subject, "is"). Wording only; AC form is `"<what> is not available on <Kind::display>"`.
- src/ui/app/connection.rs `open_connection` — a bad Redis database index now spawns a Redis thread and then drops it via `connect_failed` → `close_link` (before: no thread started). It follows from `Backend::connect` living on a spawned backend, as the spec requires, and the thread ends with its dropped handle; no defect, but the test comment/behaviour change ("no Connect reaches a thread") is the only guard.
- src/ui/app/tests/redis.rs (`a_fixed_profile_stops_complaining_in_the_tree`) — `drop(workers.last());` is a no-op (drops an `Option<&_>`); delete it.
- `send_to`/`send_kv` keep their own `match &link.backend` — outside the AC list (not one of the four named fns), so not a defect; just note the verbs cover connect/execute/disconnect/shutdown only, not Explain/KvCommand.

None block the card's acceptance criteria.

VERDICT: accept

KANBAN-DONE R-12
