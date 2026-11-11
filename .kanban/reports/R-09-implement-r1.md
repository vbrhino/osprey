# R-09 — implement report (round 1)

## Files

| file | change |
| --- | --- |
| `tests/uat/sql.rs` | + `filtering_orders_of_one_customer`, `sorting_orders_newest_first`, `two_connections_side_by_side`; private `open_orders` (tree walk shared by the two orders scenarios) |
| `tests/uat/redis.rs` | new: `a_redis_customer_opens_as_fields_and_values`, `a_read_only_cache_refuses_a_set`; private `cache_profile`, `open_cache` |
| `tests/uat/main.rs` | `mod redis;` |
| `tests/uat/support.rs` | `redis_server()` (refuses port 6379), `click_containing`, `editor_text`, `wait_for_editor`, `bar_texts`, `first_text_starting_with` |

No `src/` change, no `Cargo.toml` change. Commit `29f4b02` on `R-09`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

green: fmt clean, clippy clean (`--all-targets -D warnings`), `cargo test -q` → 895 passed, 0 failed, 5 ignored (lib) + the example suites green.

## UAT run

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test uat -- --ignored --test-threads=1
```

```
redis::a_read_only_cache_refuses_a_set                     ok
redis::a_redis_customer_opens_as_fields_and_values         ok
sql::a_read_only_production_profile_refuses_a_delete       ok
sql::browsing_a_table_shows_its_first_thousand_rows        ok
sql::filtering_orders_of_one_customer                      FAILED
sql::sorting_orders_newest_first                           ok
sql::two_connections_side_by_side                          ok
6 passed; 1 failed
```

Screenshots: `target/uat/<scenario>/NN-<step>.png`, 2–5 per scenario, all seven scenarios covered.

## The one red scenario — an app bug, not a test bug

`filtering_orders_of_one_customer` gets the behaviour right and the SQL wrong:

- the chip goes in, Enter runs it, the status line shows **25 rows** — the filter reached the server;
- the editor holds `… WHERE [customer_id] = N'42';` instead of the accepted `… WHERE [customer_id] = 42;`.

Cause: `src/db/worker.rs::columns_of` names a column's type with the Debug of tiberius'
`ColumnType` (`"Int4"`, `"BigVarChar"`, `"NVarchar"`, `"Bitn"`, …), while
`src/model/sort.rs::value_kind` matches SQL type names (`int`, `varchar`, …). Only
`Datetime2` happens to line up. So most columns of a browsed table arrive as `ValueKind::Other`:
an int filter is quoted as `N'42'`, and a varchar column loses its `contains` operator (the chip
offers only `= / <> / is null / is not null`). `tests/live.rs:548` pins the current naming
("the server type in the driver's own words"), so the fix is either to translate `ColumnType` to
its SQL name in `columns_of`, or to teach `value_kind` the driver's names — both in `src/`, which
R-09 excludes. The scenario asserts the accepted form and stays red until that lands.

## Also open

- `ui::theme::pill` paints its text from a galley with no `WidgetInfo`, so the environment pill
  (`tst` / `prod`) has no accessible name. `two_connections_side_by_side` therefore asserts the
  bar's profile name and the `READ ONLY` chip, not the pill. Worth a card: the pill is the one
  place the app marks a production connection in colour only.
- First run of the session (cold target dir, cold SQL Server): R-08's
  `a_read_only_production_profile_refuses_a_delete` failed once on `click("New tab")` — the label
  never appeared within the 10 s find deadline. Every later run (7×) was green; not reproduced,
  not changed.

KANBAN-BLOCKED R-09 — `filtering_orders_of_one_customer` cannot pass without a `src/` change (column type names in `db/worker.rs::columns_of` vs `model/sort.rs::value_kind`); R-09's boundary is `tests/uat/*` only. The other four scenarios are green and committed.
