# R-17 review — test-coverage, round 1

7 index_tree tests pass.

## Findings

1. `src/ui/index_tree.rs` `reset_forgets_the_listing_the_fields_and_the_filter` — name promises more than it checks. After `reset()` + `request()` the tree is `Loading`, so `show` draws only the filter box and "loading…" whatever `fields`, `open` or `filter` still hold. Dropping `fields.clear()`, `open.clear()` or `filter.clear()` from `reset` keeps it green. The trailing `!any(contains('a') && TABLE)` assert is vacuous. Fix: after reset, answer the new listing with the same index, draw, and assert it is collapsed (no field rows, no `ListFields` suppressed on re-expand) and that the filter text is gone (an unrelated index shows).
2. Per-index pending tracking (AC: "pending tracked per index") — only one index is ever expanded. A bug that shares one pending id across indices, or has `store` ignore the `index` key, passes. Missing: expand `a` and `b` (two distinct `ListFields` ids); answering `b`'s id with `index: Some("a")` returns false and stores nothing; answering each correctly fills only its own index's rows.
3. `apply` for fields: no stale-id or unawaited-index case. The first test covers stale ids and wrong-kind answers for the listing only. An `EsListed { index: Some("x") }` for an index never requested, or with a wrong id, is untested. Dropping the `id == request_id` check in the fields branch of `store` goes unnoticed.
4. `apply` on `EsListFailed` with a stale or wrong id is untested (only the matching failure is). A failure for another request would wrongly replace a Ready listing.
5. Failed index listing: `show` renders the error and `request()` re-requests; `request` retry is tested, but nothing asserts the failure message is drawn instead of the list. Small UI branch; low priority.
6. `NO_FIELDS` branch of `rows` (empty mapping → "no fields" note) has no test. A regression to an empty expanded row, or to "loading…" forever, would go unseen.
7. Filter test only checks one hit and one miss. Not covered: the filter applies to aliases, and an empty filter lists everything again after clearing. Low priority.

AC coverage otherwise: the request-once and failed-listing retry, sort, detail text, case-insensitive filter, expand once, fields name+type in mapping order, failed fields retry, `Open` without expand for index and alias, and `show_rows` virtualisation with scroll-to-last are all tested and would fail on a break.

VERDICT: rework

KANBAN-DONE R-17
