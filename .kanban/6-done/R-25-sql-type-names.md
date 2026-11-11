---
id: R-25
title: SQL Server columns carry their SQL type name
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want number columns to filter with `=` and sort as numbers, and text columns to offer LIKE, so that table tabs and local sort work on real SQL Server results.

## Scope

- `src/db/worker.rs`: `columns_of` names the type in SQL terms
- `tests/live.rs`: the pin on the old naming

## Out of scope

- `model/sort.rs` (its SQL names are right)
- other engines

## Acceptance criteria

- [x] a pure `fn sql_type_name(ty: ColumnType) -> &'static str` maps every tiberius 0.13 `ColumnType`: Int1 tinyint, Int2 smallint, Int4 int, Int8 bigint, Intn int, Bit/Bitn bit, Float4 real, Float8/Floatn float, Money money, Money4 smallmoney, Decimaln decimal, Numericn numeric, Datetime/Datetimen datetime, Datetime4 smalldatetime, Daten date, Timen time, Datetime2 datetime2, DatetimeOffsetn datetimeoffset, Guid uniqueidentifier, BigVarChar varchar, BigChar char, Text text, NVarchar nvarchar, NChar nchar, NText ntext, BigVarBin varbinary, BigBinary binary, Image image, Xml xml, Udt udt, SSVariant sql_variant, Null null — table-tested, and every name except `udt`/`null`/`sql_variant`/`*binary`/`image`/`uniqueidentifier` maps to a non-Other `value_kind`
- [x] `columns_of` uses it; `tests/live.rs` asserts `type_name == "int"` for the `one` column (and the comment says why: filters and sort key on it)
- [x] live suite green (43): `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test --test live -- --ignored --test-threads=1`

## Artifacts

- brief (= plan): `.kanban/briefs/R-25.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-25-*.md`

## Log

- 2026-11-11 `1-requirement` — found by UAT scenario run R-09 (2026-11-11).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 14:18 kanban-flow: implement on local
- 2026-11-11 14:29 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 14:50 overseer: functional accept — SQL type names; proven by UAT filter scenario → 6-done
