# Y-53 review — code-guidelines r1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- none actionable. Borrows replace the per-frame `HashMap<i64,String>`, `current_db` closure and bar `to_owned()`/`clone()`; the confirm label is now a `&'static str` const pair; no `#[allow]`, no dead code (`confirm_writes_label` removed, `HashMap` import dropped from view.rs).
- note (not a defect): `show_schema_compare` early-return guard matches `SchemaCompare::show`'s own `!self.open` guard; consistent.

VERDICT: accept

KANBAN-DONE Y-53
