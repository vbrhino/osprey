# V-01 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q` all clean. No `#[allow]`, no dead code found.

Findings:
- src/db/worker.rs:~1371-1393 — `open.is_none() { continue }` followed by `let Some(..) = open.as_mut() else { continue }`: the same check twice; the second `else` is now unreachable. Needed only to appease the borrow of `open` around `flush(&mut open)`; a comment or a `let Some(..)` after the pause block with the first guard as `if open.is_none()` is fine, but the leftover "protocol break" comment now sits above the first guard, not the one it explains. Taste-level.
- src/db/worker.rs:~68 — `WorkerHandle` is a field-for-field copy of `engine::Handle<C>` plus `allowance`; `KvHandle`/`EsHandle` still use `Handle`. Duplicated shape that must be kept in sync. Acceptable given scope (allowance only on the DB worker), but a `Handle` extension field would avoid it. Taste-level.
- src/db/worker.rs:~1146 — `Ok(()) => {}` on a `Result<(), _>`: `match` arm with empty body; could be `if let`-free by propagating, but the other arms return/set state, so the match is fine.
- Scope note: card names `src/db/protocol.rs` for `Event::Paused`; it landed in `src/engine/event.rs`, where `Event` lives. Correct placement.

VERDICT: accept
KANBAN-DONE V-01
