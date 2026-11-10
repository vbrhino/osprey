# P-07 review — architecture (r2)

Scope: `git diff build...HEAD` still touches only `src/db/catalog.rs`; the public signatures match `.kanban/architecture.md:298-305`; no threading surface touched. `cargo fmt --check`, `clippy -D warnings` and `cargo test` (254 passed) are green.

r1 blocker resolved: `catalog_query` selects `RTRIM(o.type)` (`src/db/catalog.rs:237`), and `fold_catalog` trims as well (`:332`), so the space-padded `char(2)` codes now map to their kind. The private `fold_catalog`/`CatalogRow` split exists so the fold can be tested without a server. That is justified and is not over-engineering.

## Findings

- `src/db/catalog.rs:237` and `:332`: the type code is trimmed twice, once in SQL and once in Rust. Either trim alone is enough. Keep one so the next reader does not wonder which one is load-bearing. This is cosmetic and does not block.
- `src/db/catalog.rs:205`, carried from r1 for the overseer and not counted toward the verdict: `OBJECT_DEFINITION(OBJECT_ID(@P1))` reads the session's current database. A view or procedure in another database therefore yields `no definition` (now reported explicitly instead of `""`), or in the worst case the source of an unrelated object with the same id. The AC prescribes this expression. `{db}.sys.sql_modules.definition` would be correct.

VERDICT: accept
KANBAN-DONE P-07
