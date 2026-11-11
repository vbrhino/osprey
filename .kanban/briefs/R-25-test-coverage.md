# Review brief R-25 — facet: test-coverage

You review ONE facet of card R-25. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want number columns to filter with `=` and sort as numbers, and text columns to offer LIKE, so that table tabs and local sort work on real SQL Server results.

## Scope

- `src/db/worker.rs`: `columns_of` names the type in SQL terms
- `tests/live.rs`: the pin on the old naming

## Out of scope

- `model/sort.rs` (its SQL names are right)
- other engines

## Acceptance criteria

- [ ] a pure `fn sql_type_name(ty: ColumnType) -> &'static str` maps every tiberius 0.13 `ColumnType`: Int1 tinyint, Int2 smallint, Int4 int, Int8 bigint, Intn int, Bit/Bitn bit, Float4 real, Float8/Floatn float, Money money, Money4 smallmoney, Decimaln decimal, Numericn numeric, Datetime/Datetimen datetime, Datetime4 smalldatetime, Daten date, Timen time, Datetime2 datetime2, DatetimeOffsetn datetimeoffset, Guid uniqueidentifier, BigVarChar varchar, BigChar char, Text text, NVarchar nvarchar, NChar nchar, NText ntext, BigVarBin varbinary, BigBinary binary, Image image, Xml xml, Udt udt, SSVariant sql_variant, Null null — table-tested, and every name except `udt`/`null`/`sql_variant`/`*binary`/`image`/`uniqueidentifier` maps to a non-Other `value_kind`
- [ ] `columns_of` uses it; `tests/live.rs` asserts `type_name == "int"` for the `one` column (and the comment says why: filters and sort key on it)
- [ ] live suite green (43): `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test --test live -- --ignored --test-threads=1`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
