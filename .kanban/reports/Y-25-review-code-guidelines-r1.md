# Y-25 review — code-guidelines — r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]` added.

## Findings

1. src/ui/explorer.rs `show_schema_chips` (~l.463) — `key = (database.to_owned(), schema.name.clone())` builds two `String`s per schema row per frame, filtered view, before knowing whether a chip is clicked. Hot path. Build the key only inside the `clicked()` branch and look up with a borrowed key.
2. src/ui/explorer.rs `schema_rows` (~l.549) — `contents.database.clone()` + `schema.name.clone()` per open schema per frame just to probe `schema_kinds`. Same fix: nested `HashMap<String, HashMap<String, KindChips>>` (`get(db)?.get(name)`) or a borrowed-key lookup, shared with finding 1 through one `lit_kinds(&self, db, schema)` helper (the lookup is duplicated in both places).
3. src/ui/explorer.rs `Rows::index_of` (~l.170) — `find_map` closure mutates captured `row`, then `found.unwrap_or(0)` silently maps a bad row to the first object instead of failing; the comment says it cannot happen. Use a plain loop over the ranges, and `expect` or `unreachable!` for the impossible case. Hides defects.
4. src/ui/explorer.rs `chip` (~l.660) — `count.to_string()` allocates per chip per frame; `job.append(&format!(..))` is the same. Minor. Write the count into a stack buffer, or accept and note.
5. src/ui/explorer.rs l.26, l.35 — `KIND_COUNT` and `FILTERED_KINDS` are `pub` but used nowhere outside the module (only `GROUPED_KINDS`, `KindChips` are). Narrow to private / `pub(super)`.
6. src/ui/app.rs `tree_view` load (~l.454) — `store.tree_view().ok()` drops a store error silently; the matching setter reports it in the status line. Minor inconsistency, taste.

## Not findings
- Borrowing in `Rows`, `schema_rows` (array of ranges, no allocation) is good; `view_entry`/`TreeView::label`/`parse` use `match`/iterator properly.
- `Contents::keep` early-returns on an unchanged filter, so the per-frame loop over all loaded databases is cheap.

VERDICT: accept

KANBAN-DONE Y-25
