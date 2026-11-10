# P-07 review — code-guidelines — round 2

Scope: `git diff 7f84c98..f853ffc` (fix commit, `src/db/catalog.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: green (254 passed). No `#[allow(..)]`.

## Round-1 findings

- Padded `o.type` — **fixed**: `RTRIM(o.type)` in `catalog_query` plus `.trim()` in `fold_catalog`; `fold_catalog` is unit-tested with padded codes (`every_type_code_folds_to_an_object_of_its_own_kind`). Live test not added; the extracted fold covers the defect.
- Per-row allocations — **fixed**: `CatalogRow<'a>` borrows `schema`/`name`/`code` via `required`/`text_at`; `to_owned()` only when a new `CatalogObject` is pushed.
- NULL `OBJECT_DEFINITION` → `Ok("")` — **fixed**: `text_opt(row, 0)?.ok_or_else(|| "no definition: …")`.
- `rows` shadowing — **fixed**: helper renamed `first_result`.

## New defects from the fix

None. Non-blocking notes:
- `src/db/catalog.rs` test helper `row` doc says `sys.objects.type` is `nchar(2)`; it is `char(2)`. The padding claim holds either way.
- `a_missing_object_is_reported_by_its_quoted_name` checks `format!` + `qualified`, not `definition` itself; it duplicates the message text instead of exercising the code path.

VERDICT: accept

KANBAN-DONE P-07
