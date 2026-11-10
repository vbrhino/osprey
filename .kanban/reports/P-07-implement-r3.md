# P-07 — implement r3

Round 3: architecture **accept**, code-guidelines **accept**, test-coverage **rework**. The rework
finding and both non-blocking notes are addressed. Only `src/db/catalog.rs` touched.
Commit `2ed58a2` (on top of r2 `f853ffc`).

## Findings fixed

| # | Finding (seat) | Fix |
|---|---|---|
| 1 | **blocker** — the AC `not found: [s].[o]` had no test that fails when it breaks: `a_missing_object_is_reported_by_its_quoted_name` built the message itself, so it only exercised `qualified`; the `no definition` branch r2 added was untested (test-coverage) | the row→result step moved out of `definition` into the pure `definition_text(answer: Option<Option<&str>>, schema, object)` that `definition` calls (`rows.first().map(\|row\| text_at(row, 0)).transpose()?`). New test `definition_answers_a_source_no_source_or_no_such_object` asserts all three answers: source → `Ok`, `Some(None)` → `no definition: [dbo].[v_secret]`, `None` → `not found: [dbo].[a]]b'c]`. Mutation-checked: changing the message to `missing: {name}` fails the test |
| 2 | the type code was trimmed twice, in SQL and in Rust — keep one so the next reader knows which is load-bearing (architecture, cosmetic) | `RTRIM(o.type)` dropped from `catalog_query`; the `.trim()` in `fold_catalog` is now the single trim, and the reason is stated on `CatalogRow`. Mutation-checked: dropping `.trim()` fails 3 fold tests |
| 3 | test helper doc claimed `sys.objects.type` is `nchar(2)`; it is `char(2)` (code-guidelines, note) | wording is now type-agnostic — "fixed width, so a one-letter code arrives with a trailing space" — in both the test helper and `CatalogRow` |

## Tests

15 in `db::catalog` (count unchanged: one test replaced by a broader one).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean, clippy `Finished` with no warnings, `254 passed; 0 failed; 3 ignored`
(lib), `2 passed` (example), `22 ignored` (`tests/live.rs`). No server touched (port 1433 untouched).

## Left open

- **`OBJECT_DEFINITION` reads the session's database** — carried by architecture in r1 and r2 for the
  overseer, not counted toward its verdict. The AC prescribes `OBJECT_DEFINITION(OBJECT_ID(@P1))`
  verbatim, so it stays; scripting an object outside the connection's current database now answers
  `no definition: [s].[o]` rather than an empty script. Correct fix needs a card change:
  `LEFT JOIN {db}.sys.sql_modules m ON m.object_id = o.object_id` with `m.definition` in the ELSE.
- Live coverage of both queries belongs to P-08 (`tests/live.rs` has no `catalog`/`definition` case and
  this card's boundary is `src/db/catalog.rs`); the fold and the definition answer are covered purely.
- `STRING_AGG … WITHIN GROUP` needs SQL Server 2017+; separators are literals, newlines are prefixed per
  line, so no non-constant separator is relied on.
- System objects are not filtered (`is_ms_shipped`), consistent with N-06's object queries.

KANBAN-DONE P-07
