# Y-55 review — test-coverage (r1)

Tests run: `cargo test -q` passes.

## Findings

1. src/store/recents.rs:241-288 — the "another server untouched" check cannot fail. The other server's rows are seeded AFTER the 600 touches, so no prune ever runs while they exist. Dropping `server_name = ?` from the DELETE or its subquery still passes. Seed the other server first, with a `last_used` older than every touch, then touch.
2. src/store/recents.rs:241-288 — `last_used` ordering is not exercised. All 600 touches share about the same `now_ms()`, so survivors are decided by the `rowid DESC` tiebreak. `ORDER BY rowid DESC` alone, or `last_used ASC`, may also pass. Seed rows with explicit, out-of-rowid-order `last_used` values near the cap (an old row inserted last must be evicted) and assert which ones survive.
3. src/store/recents.rs — no test that re-touching an existing object at the cap evicts nothing and bumps its recency. This is the upsert path, where the row count does not grow. A bug that prunes on every touch, or ignores `ON CONFLICT`, goes unseen. Also untested: a touch on a server under the cap deletes nothing.
4. src/store/views.rs:217-265 — there is no test at the exact cutoff (`updated_at == now - 180d`, kept by `<`). The 181 and 179 day cases leave `<` vs `<=` unpinned. This is minor.
5. src/ui/app/tests/housekeeping.rs:49-52 — `app.store.is_some()` catches nothing: `prune_store` returns a `Vec` and cannot abort startup. The `eprintln!` loop in `App::new` (app.rs:503) is not asserted: the criterion "logged" rests on the returned strings only. The reverse case, a history failure still pruning views, is also untested. The two-element array is built eagerly, so this is low risk.

## Criteria map

- 600 touches leave 500, the newest: covered. Other-server isolation: weak (finding 1).
- View older than 180 days gone, fresh one stays: covered.
- Prune failure logged, startup continues: partly covered (`prune_store` reports the failure and continues; the log call is not asserted).

VERDICT: rework

KANBAN-DONE Y-55
