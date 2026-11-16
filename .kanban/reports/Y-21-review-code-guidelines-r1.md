# Y-21 review — code-guidelines, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]` added, no dead code found.

Findings (taste-level, non-blocking):

- src/ui/explorer.rs `schema_menu` — the favourite and hide entries repeat the same push of `SetSchemaMark` (clone database and schema, `then_some`, `ui.close()`) — a small local helper taking the mark to toggle would remove the duplication.
- src/ui/explorer.rs `schema_menu` — `UNSTAR.to_owned()` / `format!` build a `String` just to pass to `ui.button`; a `Cow<str>` or `&str` plus a formatted branch avoids the allocation. Menu-only, not a hot path.
- src/ui/explorer.rs `show_schemas` — three `Vec<&str>` are built every frame per open database. They borrow, so no string copies; cost is small.
- src/ui/app/panels.rs `set_schema_mark` — `server_name.clone()` is taken only to build `DbKey` while the original is kept for `reload_favorites`; a borrow of the key's field would do.

VERDICT: accept

KANBAN-DONE Y-21
