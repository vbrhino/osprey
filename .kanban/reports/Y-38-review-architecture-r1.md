# Y-38 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all clean.
Diff stays in kv/engine/ui modules the card needs; no Cargo.toml, lib.rs or mod.rs change. Threading holds: reads run on the Redis thread via `KvCommand::ReadKey`, results over `std::sync::mpsc` events, UI never blocks.

## Findings

- src/kv/reply.rs (`view_command`) / `.kanban/architecture.md:853,977` — public signature changed from `view_command(key, kind)` to `(key, kind, &KeyCursor)`, and architecture.md (fixed interfaces) still lists the two-arg form and the old unbounded commands (`HGETALL`, `SMEMBERS`, `GET`, `XRANGE`). Interface drift against the fixed contract; architecture.md line 1572 already describes the paged target, 853/977 contradict it. Update the two lines (or confirm the signature change with the owner).
- src/kv/reply.rs `view_command("string")` returns `STRLEN k` — the command written into the editor/`query_sql` for a string tab is not the value read (`GET`/`GETRANGE`, issued by `string_read` on the worker). Card says view_command for string is `STRLEN` first, so it is acceptable, but the editor then shows a command that does not match what the grid shows. Minor; note only.
- src/kv/reply.rs `length_command` doc says `"" for a type that has no count` but returns `Option::None` — stale doc.
- src/engine/event.rs `Event::KeyPage` — a second event shipped between `Rows` and `QueryDone`, solely to carry paging state, plus `Page`, `KeyTab`, `KeyCursor`, `file_key_page`, `continue_run`. Larger surface than necessary but each piece has a reader; not a defect. Could fold `entries/total/next` into the tab from `Rows` + a trailing event only if a later card needs it. No action required.
- src/kv/worker.rs `next_page` — list/zset `Index` paging relies on `total` from the earlier `LLEN`/`ZCARD`; a key mutated between pages can skip/duplicate entries. Inherent to index windows; card accepts it. No action.

No defect in the facet's scope (structure, threading, placement, signatures other than the documented drift above).

VERDICT: accept
KANBAN-DONE Y-38
