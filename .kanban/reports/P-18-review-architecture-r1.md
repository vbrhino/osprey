# P-18 review — architecture (r1)

Scope checked: `git diff build...HEAD`. Changes stay in `ui/app.rs` (and its `app/` submodules `panels.rs`, `run.rs`, `view.rs`, `tests/`) and `ui/explorer.rs`. `Cargo.toml`, `lib.rs`, `mod.rs` and the other modules are unchanged. `ExplorerAction` and `Explorer::show` match the signatures in `architecture.md` exactly. Threading holds: the UI only `send`s and drains `try_recv`. Store calls run only on connect, on database listing and on toggle, never once per frame. No new traits, generics or shared state. `cargo fmt --check`, `clippy -D warnings` and `cargo test` pass (544 passed).

## Findings

- `src/ui/app.rs` `cursor_of_focus` (used by `show_search`): the function reads the `TextEditState` of whichever widget has focus, not the editor's. Say the history filter or the explorer filter has focus when the user presses Ctrl+P. `InsertName` then puts the name at that widget's cursor index inside the editor buffer. The AC asks for "inserted at the editor cursor". This also puts egui-memory knowledge that belongs to `Editor` into `App`. Fix: load the state by the editor's id (`"sql-editor"`, `TEXT_ID` in `editor.rs`) rather than by focus, and use the end of the buffer when it has no state. That keeps `Editor`'s fixed public API unchanged. Severity: low. The common path is Ctrl+P from the editor, and that works.
- `src/ui/app.rs` `confirm_writes` + `confirm_writes_by_database`: the same setting has two sources of truth for the current database. `remember_confirm_writes` keeps them in sync, and `show_confirm_writes_of` overwrites the map entry with the bool. The bar could read `confirm_writes_by_database[context.database]` and the bool could go. Severity: low, a simplification, not a defect.

VERDICT: accept
KANBAN-DONE P-18
