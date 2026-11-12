# F-28 review — test-coverage (r2)

`cargo test -q` passes (1235 passed). r1 findings:

- nested + typed parent: fixed (`lines` nested with child `lines.sku`).
- multi-index dedup/sort: fixed (`a_field_of_several_indices_is_listed_once_in_order`).
- explicit refresh interval: fixed (`-1` asserted).
- human_size boundaries / n/a: fixed (0, 1023, 1024, 1 MiB, u64::MAX; null and "lots").
- worker failure policy + GET-only: fixed (partial 403 and all-4-fail tests).
- apply(): `QueryFailed` -> retry via click and `forget` on reconnect: fixed. Details slot on index tab asserted via "Documents" text.
- live test: now asserts docs, store size, shards, replicas, alias, dotted fields.

Remaining (minor, not a defect in the criteria):
- src/ui/app/index_details.rs `apply` — events for another profile or an unknown query id passing through unchanged are still untested. Taste-level; no acceptance criterion rests on it.

No new defects from the fixes.

VERDICT: accept
KANBAN-DONE F-28
