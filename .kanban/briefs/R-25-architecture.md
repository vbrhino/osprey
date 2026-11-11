# Review brief R-25 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
