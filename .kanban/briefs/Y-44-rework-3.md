# Y-44 — Elasticsearch hits: readable nested fields, meta columns only when they matter

You implement card Y-44 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-44-*.md`. Nothing else on the
board concerns you.

## Goal
The "komt er sowieso" part for ES on the renders page.

## Constraints
- Display transform only (as the Performance rule allows for visible cells); the result set keeps raw values so export/copy stay canonical.

- Live Elasticsearch: `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`; fixture
  index `shop-orders-2026` (20 000 orders, `lines` nested `sku`/`qty`).

## Boundaries
`src/es/reply.rs`, `src/ui/grid.rs` (display), `src/ui/app/view.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 3: fix these review findings (your code is on this branch)

### architecture
# Y-44 review — architecture (r2)

fmt, clippy -D warnings, cargo test: all green.

r1 findings
- `_score` scanned filter context — FIXED. `scores` now starts at `query`, skips filter/must_not/post_filter/aggs/highlight, and requires a clause body to be an object; tests cover filter chip, field named `match`, aggs, no body, bad JSON, and the console of an index tab end to end. No new defect seen.
- `1 statu` singular — FIXED. `singular`/`plural` handle ies/es/s, keep `status`/`address`-style names; no new defect seen.
- Contract drift — NOT FIXED. `column_widths` still has the extra `documents: bool` parameter and `GridView` the `documents` field, but `.kanban/architecture.md:456-457` and `:916-917` still list the old signature/struct (no .kanban change in `git diff build...HEAD`). The brief demands the exact listed public signatures. Fix: update both architecture.md entries (or drop the public param), one line each.

Changes since r1 that I checked (instant shape tightening, `column_types` laziness, `weak_column` match on `TabSource`, `spans_indexes`): no new defects.





### test-coverage
# Y-44 review r2 — test-coverage

`cargo test -q`: green (1962 unit + integration; live tests ignored). I did not run fmt or clippy.

## r1 findings

| # | state |
|---|---|
| 1 export | fixed: `Format::Json` export asserted to carry `A-1` and not `2 lines` |
| 2 SCORING_CLAUSES | fixed: loop over all 10 clauses, nested `bool.must`/`should`, `function_score`, `None` body, bad JSON |
| 3 filter context | fixed and pinned: `filter`/`must_not`/aggs and a field named `match` give no `_score`. Console test added in `index_query.rs` |
| 4 array summary | fixed: table covers dotted path, singular and plural, `status`, `city`/`cities`, `box`, mixed and nested arrays |
| 5 `{1 field}`, `{0 fields}`, `[abc` | fixed |
| 6 date tooltip and shape | fixed: hover asserted for date; fraction, offset, `date_nanos` and near-misses incl. non-ASCII. For `lines`, `hovered` asserts the raw JSON on hover |
| 7 keyword column stays raw | fixed |
| 8 weak `_id` | partly fixed: app-level test asserts `2 lines` and the `_id`/row number are weak. The "no `_id` column → None" and key-tab arms of `weak_column` are still untested |
| 9 non-index tab wiring | NOT fixed |
| 10 scalar list | fixed: short list, non-string items, 20/21 items, multi-byte cut |
| 11 `spans_indexes` | fixed: no `_index`, and one hit missing it |
| 12 column order | fixed: combined `match`/`_index`/`_score`/fields/`_id` test |
| 13 UAT positive control | fixed: `sees_exactly("_id")` at es.rs:66 |
| 14 live `lines` | accepted as-is (covered at app level and in the UAT) |
| weak test `columns().len()==1` | fixed: asserts the name |

## Still open

1. src/ui/app/tests/index_tabs.rs — no test that a non-index tab (SQL/Redis result with a JSON `varchar`) stays raw through `show_results`. `documents` is wired in two places in view.rs (`column_widths` call and `GridView`), both from `tab.index().is_some()`. If either is always true, a SQL result holding `[{"a":1}]` shows `1 a`, and no test fails. Only the grid-level `documents: false` test exists. Add one app test: SQL tab with a JSON cell draws the raw text, and the `_id`-named column on a SQL tab is not weak (covers `weak_column`'s `_ => None` arm).

No new defects from the fixes.




