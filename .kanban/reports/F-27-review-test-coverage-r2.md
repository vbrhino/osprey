# F-27 review — test-coverage, round 2

Fix commit 9491fcf. `cargo test -q profile`: 98 passed (was 95).

## Round-1 findings

- `shape` with real profile — fixed (reply.rs): real profile body, asserts 2 sets, `time_ms` column, 3 rows, hits set first; duplicate assertion removed.
- Kind gate / non-Elastic — fixed (tests/es.rs): SQL connection with toggle on shows no "Profile" and sends `SELECT 1` unchanged.
- Toggle off default — fixed: ES run without toggle sends the text as typed.
- `with_profile` unparsable text — fixed: `"oops\nGET /a"` returned unchanged.
- Pre-existing `"profile": false` — fixed: overridden to true.
- `profile_set` total==0, multi-root, depth>=2 — fixed: s0 two roots 25/75, s2 zero-time 0.0, s3 depth-2 `"    C"`.
- `percent_is_per_shard` weakness — fixed: two roots across two `searches` in one shard plus other shards.
- `asks_profile` — fixed: false, string `"true"`, non-search path rejected.

## New defects from the fix

None found. The `with_profile` visibility change to `pub(crate)` is harmless.

VERDICT: accept

KANBAN-DONE F-27
