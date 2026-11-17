# Y-43 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.
Scope: 14 files, all inside the module set the card touches (kv, ui, tests); no Cargo.toml/lib.rs/mod.rs change except `tests/mod.rs` registering the new test module. Threading holds: the UI only sends `KvCommand::FolderTable`; the worker owns the connection, pipelines in batches of 50, checks cancel per batch, reuses `QueryStarted/Rows/Done/Failed` events over `std::sync::mpsc`.

Findings:
- src/ui/key_tree.rs:~195 and ~490 — `folder_keys` and `only_hashes` repeat the same `source(...)`/`starts_with(prefix)` filter — two places must stay in step or the menu offers a table the read then fills differently. Minor; one shared iterator helper would do. Not blocking.
- src/ui/app/panels.rs:~372 + src/kv/worker.rs:~818 — the 200-key cap is applied twice (UI `take(FOLDER_KEYS)` for the status, worker slice again). Intentional (worker guards itself), harmless. No action.
- src/ui/tabs.rs `open_folder` — reopening an already-open folder tab only selects it and keeps stale rows; refresh is hidden for folder tabs (refresh.rs). Documented in the doc comment, matches "read once when the menu is used". No action.

No over-engineering found: one command, one enum variant, one `FolderTab` struct, one grid `open` column hook; no new traits or generics.

VERDICT: accept
KANBAN-DONE Y-43
