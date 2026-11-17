# Y-38 review — test-coverage (r2)

fmt/clippy/test clean (1833 passed; live tests ignored, not run).

## r1 findings
1. `next_page` untested — fixed: moved to `kv::reply`, table test `the_next_page_starts_where_this_one_left_off` covers exact-count list/zset, None total, short window, stream short page, scan cursor 0, string/unknown.
2. `ResultStarted` only on Start — fixed: `set_opens` asserted in live hash, set, list, zset, stream tests.
3. `shown`/`total` reset on fresh run — fixed: asserted in tabs test.
4. List first page 1000 — fixed: live list asserts `page.len() == PAGE` on page 0.
Also closed: live set + zset tests, `key_status` 1 MiB boundary and `total: None`, failed `Load more` keeps rows and cursor, unknown-kind sends `ReadKey { kind: "" }`, `page_entries` list/set cases.

## New defects from the fixes
None.

VERDICT: accept

KANBAN-DONE Y-38
