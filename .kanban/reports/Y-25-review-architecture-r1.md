# Y-25 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (1653 pass).

Scope: only store/settings, ui/{explorer,tree,conn_tree,app,app/panels,app/view}, tests, examples/perf_frames. No Cargo.toml, lib.rs or mod.rs change. Threading untouched (no new channel/thread; the setting write is a sync SQLite call on the UI thread, same as the other `app_settings` writes). `TreeView`, `Store::tree_view/set_tree_view`, `ExplorerAction::SetTreeView` match the architecture signatures exactly.

Findings:
- src/ui/explorer.rs:26 — `KIND_COUNT` is `pub` but used nowhere outside explorer.rs (only `KindChips`/`GROUPED_KINDS` cross the module) — widens the public surface for nothing; make it private.
- src/ui/explorer.rs:230 / src/ui/tree.rs:33 — `Explorer::show` and `TreeCtx` change shape (`&mut TreeCtx`, `view`, `kinds`) and `TreeLook`, `KindChips`, `GROUPED_KINDS` are new public items; `architecture.md` "Object tree views" names none of them (its `Explorer::show` block still lists the old args). Needed by the design, so not a code defect — the architecture doc should be updated to match.
- src/ui/conn_tree.rs:119-128 — the `failed` message moves from `show_profile` to the caller loop; unrelated to Y-25 beyond dropping a parameter. Behaviour-neutral, harmless; noted as scope drift only.

No defect against the facet: view lives in one app-wide field, one flat virtualised list per schema, grouped chip state app-wide, filtered chip state per schema row kept in-session (matches "out of scope: persisting per-schema chips"). No extra traits/generics.

VERDICT: accept
KANBAN-DONE Y-25
