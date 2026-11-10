# P-07 review — code-guidelines — round 1

Scope: `git diff build...HEAD` (only `src/db/catalog.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (250 passed). No `#[allow(..)]` added.

## Findings

- `src/db/catalog.rs:299` + `:327` — **defect** — `sys.objects.type` is `char(2)`, so the server sends `'U '`, `'V '`, `'P '` space-padded; `text(row, 2)` keeps the padding and `kind_for_code("U ")` finds nothing, so `catalog` fails with `unknown object type: U ` on any database holding a table, view or plain procedure. (`definition_query` is unaffected: `o.type = 'U'` / `IN (…)` compare with trailing-space semantics in SQL.) No test catches it: the unit tests check SQL text only and `tests/live.rs` has no catalog/definition case. Fix: `RTRIM(o.type)` in `catalog_query`, or trim in Rust — and add a live test for `catalog` and `definition`.
- `src/db/catalog.rs:297-299` — needless allocation per row — `schema`, `name` and `code` are each turned into an owned `String` for every (object, column) row; `code` is only looked up and dropped, and `schema`/`name` are dropped on every row that continues the previous object. The catalog of a large database is tens of thousands of rows. Borrow with `row.try_get::<&str, _>` and call `to_owned()` only when pushing a new `CatalogObject`; the borrowed code also takes the `.trim()` from the finding above.
- `src/db/catalog.rs:280-283` — `text` maps SQL NULL to `""`, so `OBJECT_DEFINITION` returning NULL (encrypted module, CLR `PC`/`FS`/`FT`, no `VIEW DEFINITION` permission) makes `definition` return `Ok("")` instead of an error; the caller cannot tell "no source" from "empty source". Use `text_opt` and fail with a message (e.g. `no definition: [s].[o]`).
- `src/db/catalog.rs:258`, `:278`, `:293` — `let rows = rows(client, …)` shadows the helper fn `rows` with a local of the same name; compiles, but reads ambiguously. Name the helper `first_result` (or similar).

## Verdict

The first finding makes `catalog` unusable against a real server; that and the per-row allocations sit on the same three lines and are fixed together.

VERDICT: rework

KANBAN-DONE P-07
