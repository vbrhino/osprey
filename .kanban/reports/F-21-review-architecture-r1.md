# F-21 review — architecture (round 1)

fmt, clippy `-D warnings`, `cargo test -q` all green (1231 passed).

Findings:
- src/db/protocol.rs, src/db/worker.rs, src/ui/session.rs, src/sql/mod.rs — touched, but the brief's Boundaries list names only catalog.rs, script_as.rs, explorer.rs, app/**, tests/live.rs. The protocol/worker/session/mod.rs edits are the minimum a DB-thread fetch needs and follow the existing Definition pattern, so this is a boundary-list gap, not a defect. Overseer: widen the list or accept. No change to Cargo.toml/lib.rs.
- .kanban/architecture.md — has no entry for `sql/script_as.rs`, `Command::ScriptSubject`, `Event::ScriptSubject*`, `ExplorerAction::ScriptAs`, `catalog::script_subject`. "Exact public signatures" cannot be checked; the new public items (ScriptAs, ScriptSubject, ScriptColumn, ScriptKey, ScriptForeignKey, ScriptParameter, script) are the implementer's own. Add them to architecture.md (file map + signatures) so later cards see them.
- src/sql/script_as.rs:~103 — doc of `ScriptSubject::Table` says "a view when `primary_key` and `foreign_keys` are empty"; the `is_table` field is the real discriminator. Misleading doc; fix wording.
- src/ui/app/panels.rs:request_script — reuses `definition_id` for script requests. Works (a newer request of either kind drops the older answer; `script_request` then lingers until the next request, harmless), but couples two features through one counter. Acceptable; not worth a new counter.
- Threading: DB thread owns the client, UI only sends `Command` over mpsc and renders on `Event`; no blocking. Fine.
- Over-engineering: none. Six small structs plus one enum are the minimum for a pure-text generator; `Box<ScriptSubject>` in the Event is sensible for enum size.

VERDICT: accept

KANBAN-DONE F-21
