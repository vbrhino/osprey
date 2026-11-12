# F-28 review — code-guidelines r2

fmt, clippy `-D warnings`, tests pass.

r1 findings:
- store fields behind one API — fixed: `ask` lives on `IndexDetailsStore`, `by_index`/`next_id` private to the module.
- per-frame `String` alloc in `get`/`retry_failed` — fixed: nested `HashMap<i64, HashMap<String, _>>`, `&str` lookup.
- misleading test comment — fixed (no "blank" comment left).
- `path.clone()` in `collect_fields` (src/es/details.rs) — still there; minor, cold path, not a defect.
- `doc_values` default for text — fixed: default derived from field kind.

No new defects from the fixes.

VERDICT: accept

KANBAN-DONE F-28
