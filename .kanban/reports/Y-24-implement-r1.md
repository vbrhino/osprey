# Y-24 — implement report (r1)

One query per database (`Node::Contents`) answers with `Vec<DbObject>`; the tree derives schemas,
kinds and counts from that list; the filter searches the whole list.

## Commits

- `636325a` Y-24: one contents query per database, answered as DbObjects, and the tree drawn from it
- `268576a` Y-24: tests for one query per database, the filter across schemas, row counts, and the live contents answer

## Files changed

| File | What |
|---|---|
| `src/db/catalog.rs` | `Node::Contents { database }`, `DbObject { schema, name, kind, rows }`, `contents_query` (one statement), `catalog::contents`, `row_count` for the nullable partition count, tests for the query shape and odd database names |
| `src/db/worker.rs` | `Command::Explore` with `Node::Contents` answered by `Event::Contents`, failure by `Event::ExploreFailed` under the same request id |
| `src/engine/event.rs` | `Event::Contents { request_id, database, objects }` |
| `src/ui/session.rs`, `src/ui/app/events.rs` | route `Event::Contents` to the tree (plumbing only) |
| `src/ui/explorer.rs` | `Loaded::Contents(Box<Contents>)`; `Contents` (objects sorted schema→kind→name, derived `Schema` ranges per kind, cached `filter` + `hits: Vec<u32>` recomputed only when the filter text changes); filter matches name / schema / `schema.name` case-insensitively, hit drawn on `theme::bracket_fill()`; no `Databases` header row; row count weak, right-aligned, `0`–`999` / `48.2k` / `1.3M` / `2.1B`; failed branch retried by its message and by its header; tests |
| `src/ui/conn_tree.rs` | root row: tree asks `Node::Databases` as first level, no `Databases` row painted; test answers `Node::Contents` |
| `tests/live.rs` | live acceptance test of the contents answer + fixture (`y24` schema, table of 3 rows, view, procedure, function) |
| `examples/perf_frames.rs`, `src/ui/app/tests/{mod,catalog,panels}.rs` | follow the new node/event shape (`answer_contents` helper) |

`Node::Schemas` and `Node::Objects` are still in the protocol and still answered by the worker; the
tree no longer asks either (tests panic if it does). Removing them is Y-25's call.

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
108 passed, 0 failed (100 s), including
`contents_lists_every_object_of_a_database_with_its_kind_and_row_count`.

The release-only sort perf test was not run; it is expected to fail in debug and was not touched.

## Acceptance criteria

- live: contents answer lists every table/view/procedure/function of every schema with the right
  kind; `dbo.y24_counted` (3 rows) counts 3; the view's count is empty — `tests/live.rs`
- one database expand = one catalog command; opening schemas and kinds costs none —
  `opening_a_database_asks_once_and_its_branches_cost_nothing`
- filter `pay` over `dbo.EmployeePayslip`, `pay.PayRun`, `hr.Absence`: `dbo (1)` and `pay (1)` drawn,
  `hr` not drawn, `Pay` highlighted in both, clearing restores —
  `the_filter_finds_a_table_in_a_schema_the_user_never_opened`
- profile tree starts with its databases, no `Databases` row —
  `the_object_tree_starts_with_its_databases_and_no_header_above_them`
- table row carries its count weak at the right (`1.3M`, `48.2k`, `0`), a view none —
  `a_table_row_carries_its_row_count_weak_at_the_right_of_the_row`
- Y-21 still holds: favourites first, `Other schemas (n)`, `Hidden (n)`, a hit in a hidden schema
  shows under `Hidden (n)` — existing tests plus `the_filter_box_leaves_a_schema_in_its_branch`
- query text: one statement, `sys.objects` + `sys.schemas` + `sys.partitions` (`index_id < 2`,
  `SUM(rows)`, LEFT JOIN), no `dm_` view, no `COUNT(` — `contents_query_lists_every_object_of_a_database_with_its_row_count_in_one_statement`

## Notes / open points

- Beyond the brief's file list: `src/engine/event.rs`, `src/ui/session.rs`, `src/ui/app/events.rs`
  (the `Contents` answer has to reach the tree), `examples/perf_frames.rs` and
  `src/ui/app/tests/*` (their tests follow the node change).
- `src/ui/app/tests/catalog.rs`: the harness now runs that tree with `animation_time = 0`. egui
  hit-tests a collapsing body only once it is fully revealed, so a click on a schema row landed on
  nothing while the branch was still opening — a harness timing artifact, not a product change.
- Row counts are the `sys.partitions` figure, so they are as fresh as the last expand; refresh stays
  on user action only, as before.
- Kind branches are still drawn (Y-25 owns that level), filled from the per-database list without a
  query. Columns stay lazy under `Node::Columns`.

KANBAN-DONE Y-24
