# Y-21 review — architecture, round 1

Checked: `git diff build...HEAD` against `.kanban/architecture.md` (schema marks section, migration 8).
`cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: all clean (1607 passed).

Conformance:
- Public signatures match architecture.md: `SchemaMark`, `Store::schema_marks`, `Store::set_schema_mark`, `Link::schema_marks`, `TreeCtx::schema_marks`, `ExplorerAction::SetSchemaMark`.
- Migration 8 SQL is identical to the doc.
- Files touched: store (db, favorites), ui (link, tree, conn_tree, explorer, app/connection, app/panels, app tests), `examples/perf_frames.rs`. The example change is forced by the new `Explorer::show` parameter. No `Cargo.toml`, `lib.rs` or `mod.rs` change.
- Threading: no UI blocking, no new channels. The store write and read-back are synchronous SQLite calls, the same as the favourites path.
- Filtering stays on the client, with no catalog SQL change, as scoped.

Findings (minor, none blocking):
- src/ui/app/panels.rs `set_schema_mark` error path — `favorites_error` is set even when `profile_id` is not the active profile. `reload_favorites` guards this with `is_active`; the write path does not. Only the active tree can raise the action, so it is unreachable in practice. It is inconsistent with `reload_favorites`.
- src/ui/explorer.rs `labelled` — the `strong: bool` to `Name` enum and the `mark` to `mark_kind` rename touch every call site. The enum is needed for the weak (hidden) colour and the rename for the name clash, so it is justified. The diff is wider than the feature alone.

VERDICT: accept
KANBAN-DONE Y-21
