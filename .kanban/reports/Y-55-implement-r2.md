# Y-55 — implement r2

Branch `kanban/Y-55`. r1 reviews: architecture **accept**, code-guidelines **accept**, test-coverage
**rework** (5 findings). r2 answers the test-coverage findings; no behaviour change in `src/`.

Commits: `1f55073` (r1), `2896473` ("Y-55: tests that pin which rows the bound takes and which it
leaves").

## What changed

| File | Change |
|---|---|
| `src/store/recents.rs` (tests) | New helper `kept(store, server_name)` → the server's rows as `database.schema.name`. The cap test is rewritten and a second cap test added (details below). |
| `src/store/views.rs` (test) | The prune test gains a row at **exactly** `now - 180d` (kept by `<`), next to the 181-day (gone) and 179-day (kept) rows. |
| `src/ui/app/tests/housekeeping.rs` (tests) | Two tests instead of one: views refuse → history still pruned, failure named, app still starts; history refuses → views still pruned. Helpers `an_old_view`, `view_rows`. |

`src/store/recents.rs`, `src/store/views.rs`, `src/ui/app.rs` production code is unchanged from r1.

## Findings answered

| # | Finding | What r2 does | Mutation that now fails |
|---|---|---|---|
| 1 | "another server untouched" could not fail — its rows were seeded after the touches | Other server's 3 rows are seeded **first**, `last_used = 1`, older than every use in the test, so every prune runs while they exist | `DELETE … WHERE rowid NOT IN (SELECT rowid FROM recent_objects …)` without the `server_name` filter → "another server keeps every row it has" fails |
| 2 | `last_used` ordering not exercised (all touches share `now_ms`, so `rowid DESC` decided) | 499 rows seeded oldest-first (`last_used` 1 000…1 498), then `Stale` inserted **last** with `last_used = 1`; the first touch must evict `Stale`, the second must evict `Old000` and keep `Old001` | `ORDER BY rowid DESC` → both cap tests fail |
| 3 | no test that a re-touch at the cap evicts nothing and bumps recency; none that a touch under the cap deletes nothing | New test `a_touch_under_the_cap_adds_a_row_and_at_the_cap_renews_without_evicting`: under the cap a touch only adds (3 rows); filled to exactly 500, re-touching `Contract` keeps the count at 500; the next new table then evicts `Invoice` (oldest) and not `Contract` — the re-opened table's recency is what saved it | `LIMIT ? - 1` (pruning one row too many) → both cap tests fail; a plain `INSERT` instead of the upsert → the re-touch errors on the primary key |
| 4 | no test at the exact cutoff | `orders-2026-06-20` at exactly 180 days is kept; 181 days goes; 179 days stays | `updated_at <= ?` → "only the row past the retention goes" fails (2 ≠ 1) |
| 5 | `app.store.is_some()` catches nothing; the reverse failure direction untested | Second test: `DROP TABLE history` → `prune_store` reports `history not pruned: …` **and** the old view is still deleted. First test also asserts the message carries the store's reason (`read only`) and that the refused view survives for the next start. The app construction stays: it catches a housekeeping path that panics/expects on a refusal | `prune_store` written as two sequential `if let Err(…) { return vec![…] }` → "the view the store could prune is gone anyway" fails (1 ≠ 0) |

Mutation checks were run by patching the source, running the suite, and reverting; the tree is back at
the committed state (`git status` clean).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt --check` — clean.
- `cargo clippy --all-targets -- -D warnings` — clean.
- `cargo test -q` — **2027 passed, 0 failed, 6 ignored** (lib; two tests more than r1), every
  integration/example suite green. No release-only sort perf test failed — the perf examples report and
  never gate.

Live SQL suite (the card's SQL is SQLite; run anyway, servers were up):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```

→ **108 passed, 0 failed** in 102 s.

Measurement (unchanged code, re-run): `PERF_ONLY=startup_1k_100k cargo run --release --example perf_load`
→ `store_open_ms 0.26`, `app_build_ms 8.7` (both prunes inside it), `first_frame_ms 0.18`, idle median
0.15 / p95 0.16 / max 0.21, `store_kib 15448`. Round-report baseline: 0.28–0.32 / 22.5–24.2 / 3.75 /
p95 3.75–3.85 — no regression.

## Left open

- The `eprintln!` sink itself is not asserted: this crate has no log seam and stderr cannot be captured
  in-process. The tests assert the message the start prints (`index views not pruned: store: … read
  only`) and that the start continues; the printing line is one `eprintln!` in `with_worker`.
- A `break` after the first failure inside `prune_store`'s loop is not caught, because the two prunes
  are evaluated while building the array — the reviewer noted the same. The sequential-`return` form,
  which is the bug that would actually skip a prune, is caught.
- The recents bound is per server (card wording): a busy database can push another database's recents
  out; the tree shows 10 per database. Worth an owner nod if they want it per database.
- No index on `recent_objects (server_name, last_used)`: with the bound in force the prune scans ≤ 501
  rows per server, so it costs no migration; a store that grew unbounded before this card pays one
  scan on its first touch.
- `.kanban/architecture.md` untouched (architecture review called the omission of the three new public
  items consistent with `prune_history` and not blocking).

KANBAN-DONE Y-55
