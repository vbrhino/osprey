# Y-55 review — test-coverage (r2)

`cargo test -q` passes (2027 passed in the main suite).

r1 findings 1-4 are resolved:
- The other server is now seeded first and older than every touch, so it is present during each prune.
- Ordering is pinned: `Stale` is inserted last but has the oldest `last_used`, and the second touch evicts `Old000`, not the next-inserted row.
- A new test covers a touch under the cap (adds a row), a re-touch at the cap (no eviction) and a new row past the cap (evicts the oldest, keeps the re-touched row).
- The exact-cutoff view (180 days) is kept.

r1 finding 5 is resolved: the history-fails-but-views-pruned case has a test, and `view_rows == 1` shows the refused view stays for the next start.

## Findings (minor, non-blocking)

1. src/store/recents.rs — no test for transaction atomicity (a failed prune rolls the insert back). The comment claims it, but no test catches a drop of the transaction. Hard to provoke; optional (e.g. a trigger that aborts the DELETE).
2. src/ui/app.rs:503 — the `eprintln!` loop is not asserted; tests cover only `prune_store`'s returned strings. Acceptable.
3. The card's literal "600 touches" scenario is replaced by seeded rows plus 2 touches. It is equivalent and stronger on ordering.

VERDICT: accept

KANBAN-DONE Y-55
