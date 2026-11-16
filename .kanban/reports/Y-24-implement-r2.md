# Y-24 — implement report (r2, rework of review findings)

Commit: `96acc03` Y-24: one Rows value for what a branch draws, one failure path in the worker,
counts only for tables. Not pushed.

## Files changed

| File | What |
|---|---|
| `src/ui/explorer.rs` | `Rows` enum (`All(Range<u32>)` / `Hits(Range<usize>)`) with `len`/`is_empty`/`index_of`; `show_objects` takes that one value (6 args, `#[allow(clippy::too_many_arguments)]` gone); `spans` takes `&Rows` instead of a closure; `Contents` carries the `database` it lists, so `show_children` calls `show_schemas` directly and the `show_contents` let-else is gone; `keep` uses `iter_mut`; row count drawn only for `ObjectKind::Table`; tests extended |
| `src/db/worker.rs` | `explore_failed(slot, request_id, node, message, cancel)` — the `ExploreFailed` + `checked` sequence exists once, both arms of `Command::Explore` call it |
| `src/db/catalog.rs` | one-line justification on `Node::Schemas` / `Node::Objects` (a client that reads one level at a time; the tree uses `Node::Contents`), and a doc line on `children` naming `contents` as the reader of a `Contents` answer (architecture review's type-trap note) |

## Findings

| # | Finding | Action |
|---|---|---|
| 1 | `#[allow(clippy::too_many_arguments)]` on `show_objects` | fixed — one `Rows` value replaces `window` + `range` + `filtering`; `show_kinds` no longer builds a dummy `0..0` window; no `#[allow]` left in the card's code |
| 2 | `Node::Schemas` / `Node::Objects` dead in production | kept with the justification the review offered: they are still answered by the worker and covered by the live suite, and Y-25 owns the kind level. Doc lines now say so |
| 3 | worker repeats read / `forget_failed_reader` / `checked` failure | failure path folded into `explore_failed` |
| 4 | `show_contents` let-else with silent return | gone — `Contents` knows its database, `show_children` calls `show_schemas` |
| 5 | `for at in 0..len` indexing `schemas[at]` twice | `iter_mut` with `hits` borrowed |
| 6 | `kind_index` duplicates the order of `KINDS` | left: compile-checked exhaustiveness over four kinds, as the review allowed |
| 7 | `objects.clone()` per `Contents` event | left: the clone happens only when the request id is still awaited (`store`'s closure), once per database expand |

## Bug the extended test caught

`show_object` drew a count whenever `rows` was `Some(_)`, so a view the server had counted showed
`5`. The card says a view shows none — the count is now keyed on `ObjectKind::Table`.

## Tests

- `a_table_row_carries_its_row_count_weak_at_the_right_of_the_row` — fixture widened to the unit
  thresholds seen through the tree: `2.1B`, `0`, `1.0k` (1 000), `1.3M`, `999`, `1.9k` (1 999,
  truncated not rounded), `48.2k`, a table with `rows: None` and a view with `Some(5)`, neither of
  which paints a count. No unit test on the private `row_count_text`, per the brief's standards.
- `the_filter_finds_a_table_in_a_schema_the_user_never_opened` — the whole painted list is captured
  before the filter and compared after clearing it, not just `hr` reappearing.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 1645 lib tests pass, plus the integration suites (3 / 2 / 7 / 16).

Live suite (the card touches a query):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```
108 passed, 0 failed (99 s).

The release-only sort perf test was not run; it is expected to fail in debug and was not touched.

## Left open

- `Node::Schemas` / `Node::Objects` remain in the protocol with a justification; removing them is
  Y-25's call.
- The per-database `objects.clone()` on arrival stays (once per expand); a by-value `apply(Event)`
  would ripple through session/app and is outside this card.
- Kind branches are still drawn (Y-25 owns that level), filled from the per-database list; columns
  stay lazy under `Node::Columns`.

KANBAN-DONE Y-24
