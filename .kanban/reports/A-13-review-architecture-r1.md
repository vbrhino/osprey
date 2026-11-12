# A-13 review — architecture (r1)

Gate: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green. Diff touches only worker, event, ui (app/events/view/session/tabs), tests; no Cargo.toml / lib.rs / mod.rs change.

Findings:
- src/engine/event.rs:70 — `Event::BatchError` is a public variant not listed in architecture.md "Messages" (only `Info`, `StatementDone`, `TabMessage::Error` are). Needed in practice (errors must arrive before the stream's `Err`), but the contract is silent — overseer should add it to architecture.md; not a code defect.
- src/ui/app/events.rs:288 — dedup of the failing query's message against `TabMessage::Error` is by text equality. When the worker appends "; the rollback failed too: …" / "; <LOST>" to `failed`, the first error shows twice (once raw, once suffixed). Low impact (extra info, not lost info); acceptable.
- src/ui/app/view.rs:768 — missing blank line between the `}` of the previous match fn and the `/// The messages…` doc comment (next fn is glued). Style only.

Threading: worker emits via `emit` (std mpsc) on the DB thread; UI only consumes in `drain_events`; no blocking added. No extra traits/generics/abstractions; `note` helper and `TabMessage` are minimal.

VERDICT: accept

KANBAN-DONE A-13
