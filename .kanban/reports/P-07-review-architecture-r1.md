# P-07 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/catalog.rs`. No `Cargo.toml`, `mod.rs`, `lib.rs` or other module changes. Public items (`CatalogObject`, `definition_query`, `catalog_query`, `definition`, `catalog`) match the signatures in `.kanban/architecture.md:298-305` exactly. No new traits or generics; the private `rows` helper is a shared extraction used by `children`, `definition` and `catalog`, not over-engineering. No threading surface touched (async fns on the DB thread's client; no channels, no shared state). `cargo fmt --check`, `clippy -D warnings` and `cargo test` (250 passed) are green.

## Findings

- `src/db/catalog.rs:240` + `:328` — `catalog_query` selects `o.type` raw; `sys.objects.type` is `char(2)`, so the server sends `"U "`, `"V "`, `"P "` (space-padded). `kind_for_code` compares against `"U"`, `"V"`, `"P"` and returns `None`, so `catalog` fails with `unknown object type: U ` on any database holding a table, view or plain procedure — i.e. every real database. The architecture contract of `catalog` ("every table, view, procedure and function … with columns") is never met; P-08 and the completion/quick-search consumers get an error instead of a catalog. Fix: `RTRIM(o.type)` in the query (or `.trim()` before `kind_for_code`), plus a unit test that feeds a padded code to `kind_for_code`. No SQL-text test can catch this; that is why it slipped.
- `src/db/catalog.rs:205` — `OBJECT_DEFINITION(OBJECT_ID(@P1))` with a three-part name: `OBJECT_ID` resolves in `[db]`, but `OBJECT_DEFINITION(id)` reads the *session's current* database. When the explorer scripts a view/procedure in a database other than the connection's current one, it returns NULL (→ empty string, since `text` maps NULL to `""`) or the source of an unrelated object sharing that id. The AC literally prescribes this expression, so this is a card-spec gap rather than an implementer error; `{db}.sys.sql_modules.definition` joined on `o.object_id` would be correct and stays within one file. Flag for the overseer; not counted toward the verdict.

VERDICT: rework
KANBAN-DONE P-07
