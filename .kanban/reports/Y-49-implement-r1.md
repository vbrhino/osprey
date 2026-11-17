# Y-49 — implement r1

## Changed

| file | change |
| --- | --- |
| `tests/uat/support.rs` | new `click_row(name)` on `Uat` + free `row_name(text, name)` + unit test `a_tree_row_is_found_by_its_name_behind_its_glyphs` |
| `tests/uat/sql.rs` | `open_orders` and `browsing_a_table_shows_its_first_thousand_rows` reach `demo_shop` / `sales` / `orders` through `click_row`; the `Tables` wait and click are gone. Steps and screenshots unchanged. |

How `click_row` finds a row:

- a node whose accessible **label** or **value** is `name`, or `name` behind nothing but spaces and
  private-use glyphs (Phosphor range `U+E000–U+F8FF`, `src/ui/icons.rs`) — so `<glyph>demo_shop`,
  `<star><glyph>orders` match and `sales_orders` does not.
- label first, then value: a database branch is a `DisclosureTriangle` labelled `\u{e1de}demo_shop`,
  a schema/table row is a `Label` whose **value** is `\u{e25a}sales` / `\u{e476}orders` (kittest
  itself reads a `Role::Label` node's value as its label, `kittest-0.5.0/src/filter.rs:146`). The
  label pass is what keeps the connection bar's database picker (`ComboBox` value `demo_shop`) from
  being clicked.
- it clicks only after the row's rect has not moved between two frames. Without that the click was
  queued against a stale rect while the catalog answers were still arriving and opened nothing (the
  two scenarios that failed after the first fix).

## Verification

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test -q --test uat -- --ignored --test-threads 1
```

`test result: ok. 14 passed; 0 failed; 14 ignored` (the 14 ignored scenarios; the 4 non-ignored
support tests also pass: `cargo test -q --test uat` → 4 passed).

`cargo fmt --check` → clean. `cargo clippy --all-targets -- -D warnings` → clean.

Screenshots still written per step, e.g.
`target/uat/browsing_a_table_shows_its_first_thousand_rows/01-profile-listed.png … 05-orders-browsed.png`,
`filtering_orders_of_one_customer/01-orders-open.png, 02-filtered-on-customer-42.png`,
`sorting_orders_newest_first/01-sorted-oldest-first.png, 02-sorted-newest-first.png`.

## Committed

`61c7ebe Y-49: UAT SQL scenarios find tree rows by name behind their kind glyph` (not pushed).

## Left open

- Nothing in app code touched. `tests/uat/redis.rs` still reaches its key tree with
  `click_containing`; those scenarios pass, and the card puts other UAT files out of scope.
- `click("Demo tst")` for the profile row still matches an exact label; it works today because the
  connection bar that also carries `Demo tst` only exists after that click. If a reviewer wants the
  profile row through `click_row` too, that is a one-line change per scenario.

KANBAN-DONE Y-49
