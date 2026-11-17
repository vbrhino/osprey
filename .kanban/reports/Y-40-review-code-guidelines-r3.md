# Y-40 review — code-guidelines r3

Checked 7f5a7a0. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.

## r2 findings
- grid.rs per-frame `shown_text`/`moment_text` — fixed: `Forms::of` borrows the set's bytes when `needs_form` is false; otherwise one `Form` per cell, built once (test: 100 builds over 10 frames).
- grid.rs hover `to_owned`/`format!` — fixed: hover borrows `shown`.
- grid.rs stale comment — fixed, rewritten.
- value_view.rs `Entry::holds` 1 MiB compare — fixed: cell id + len + 64-byte edges.
- value_view.rs uncapped object fields — fixed: `MAX_OBJECT_FIELDS`, "… N more fields", tested.
- value_view.rs `Value::of` mut/if-let chain — fixed: `let-else` + early return.

## New defects from the fixes
None blocking. Notes (taste, not rework): `Entry.value: Option<Arc<Value>>` + `expect` could be avoided; hover no longer includes the date (date stays visible as suffix).

VERDICT: accept

KANBAN-DONE Y-40
