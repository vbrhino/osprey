# P-07 — review test-coverage r3

Scope: `git diff f853ffc..HEAD` (commit `2ed58a2`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`: clean; `cargo test -q --lib catalog`: 15 passed.

## r2 finding

| r2 finding | Status |
|---|---|
| `not found: [s].[o]` test restated the message instead of exercising `definition` | Fixed: `definition` now delegates to the pure `definition_text` (`src/db/catalog.rs:286`). `definition_answers_a_source_no_source_or_no_such_object` covers all three outcomes: source → `Ok`, NULL source → `no definition: [dbo].[v_secret]`, no row → `not found: [dbo].[a]]b'c]`. It would fail on a changed message, missing quoting, or NULL read as empty text. |

## Fix side effects

- `RTRIM(o.type)` was dropped from `catalog_query`, so padding is now handled only by `code.trim()` in `fold_catalog` (`src/db/catalog.rs:351`). The fold tests use padded codes (`"U "`, `"V "`, `"P "`), so removing that trim would fail them. The select-list assertion was updated to match. No new defect.

VERDICT: accept
KANBAN-DONE P-07
