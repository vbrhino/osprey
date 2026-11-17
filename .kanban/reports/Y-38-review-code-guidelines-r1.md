# Y-38 review — code-guidelines (r1)

fmt, clippy `-D warnings`: clean. No `#[allow]`, no dead code found.

Findings (minor, none blocking):
- src/kv/reply.rs `length_command` doc — says it gives `""` for an untyped kind and "every type the tab does not read in pages", but it returns `Option` (None) and includes `string` — stale doc, misleads the reader.
- src/ui/app/panels.rs `read_key` — `key_tab().cloned()` clones the whole `KeyTab`, then `key.next.clone()`; move `key.next` out (`key.next.unwrap_or(KeyCursor::Start)`) — needless allocation.
- src/ui/app/panels.rs `open_key_tab` — `command.clone()` plus `clone_from(&command)`: one clone more than needed (set_text(command) last).
- src/kv/reply.rs `page_entries` — lowercases `kind` twice (two `String` allocs) though `read_page` already lowercased it; match once on `kind`.
- src/kv/worker.rs `next_page` — `full.then(|| page_end_id(reply)).flatten()` reads as `if full { page_end_id(reply) } else { None }`.
- src/ui/app/view.rs `key_status` — literal `"first 1 MiB of"` duplicates `MAX_VALUE_BYTES`; derive or comment the coupling.

VERDICT: accept
KANBAN-DONE Y-38
