# Y-39 — implement r2: the two test ACs made real, plus the review nits

r1 verdicts: architecture **accept**, code-guidelines **accept**, test-coverage **rework**.
r2 answers the test-coverage findings and the minor guideline/architecture notes. No behaviour of
the shipped feature changed.

## What changed

| file | change |
| --- | --- |
| `src/kv/worker.rs` | `header_pipeline(key, kind)` extracted from `read_header`: the count command, `PTTL`, `MEMORY USAGE` and `OBJECT ENCODING` in one `redis::pipe()` with `ignore_errors()`. New unit test on the packed pipeline. |
| `src/kv/reply.rs` | `key_header` reads the replies through a `(length, rest)` split instead of `at`+`then().flatten()`; `ttl_of` binding renamed `ms` (it is milliseconds); `encoding_of` validates before it allocates (`std::str::from_utf8(bytes).ok().map(…)`); `Instant` imported. Test helper `refused(reason)`; the refusal test now also refuses `PTTL` and `OBJECT ENCODING`. |
| `src/kv/protocol.rs` | `Instant` imported instead of spelled inline. |
| `src/ui/key_header.rs` | dead branch in `length_text` gone (both arms were the same string); `encoding_text` returns `Cow<'_, str>` so the borrowed case copies nothing; tests extended (see below). |
| `src/ui/app/tests/redis.rs` | the vacuous "never per frame" test reworked; refresh and stale-header tests added. |
| `tests/live_redis.rs` | live test with a restricted ACL login. |

## Tests added or reworked, per finding

| finding | now covered by |
| --- | --- |
| 1 — "never per frame" could not fail | `a_running_countdown_is_drawn_from_the_one_read_and_never_asks_again`: the header carries `Ttl::Left(300_000)`, the row is in countdown mode — the one place a "keep it live" implementation would poll — three frames are drawn, and no further `ReadKey` may go out. It also asserts `expires in 5m 00s` is drawn, so `show` is pinned to `ttl_text` and `read_at`. |
| 2 — no refresh test | `refreshing_a_key_reads_its_header_again_and_replaces_the_row`: header A drawn, key opened again, `KeyTab.header` is `None`, one new `ReadKey` from `KeyCursor::Start`, header B shipped, then `9 fields`/`128 B`/`hashtable` drawn and `2 fields`/`64 B`/`listpack` not drawn. |
| 3 — nothing proved one pipeline | `the_header_reads_go_out_as_one_pipeline_in_the_order_they_are_parsed` (`src/kv/worker.rs`): the packed pipeline is one buffer holding four command arrays (`*2`, `*2`, `*3`, `*3`) with `HLEN, PTTL, MEMORY, USAGE, OBJECT, ENCODING` in that order; for a kind with no count, three. |
| 4 — the `ignore_errors` mechanism never exercised | live `a_login_that_may_not_weigh_a_key_still_gets_the_rest_of_its_header`: `ACL SETUSER … -@all +HSCAN +HLEN +PTTL +TYPE +INFO +CLIENT`, connect as that user, open the key → `length Some(1)`, `ttl Never`, `memory None`, `encoding None`, and the value is still read. Without `ignore_errors()` the pipeline fails and the test fails. |
| 5 — only the `MEMORY USAGE` slot refused | same unit test now also refuses `PTTL` and `OBJECT ENCODING` while count and weight answer: `length Some(2)`, `ttl Unknown`, `memory Some(9)`, `encoding None`. |
| 6 — no app-level `expires in` | asserted in the countdown test above. |
| 7 — stale `query_id` header | `a_header_of_a_read_the_tab_replaced_does_not_replace_the_row`: a `KeyHeader` under the replaced read's id leaves `KeyTab.header` `None` and draws none of its figures. |
| 8 — kind units, `Some(0)`, upper-case kind, empty-kind pill | `the_length_pill_counts_in_the_unit_of_the_type` (set/list/zset/stream/empty, `HASH`, `string Some(0)` → `0 B`) and `an_unknown_type_says_n_a_for_what_it_does_not_know`, which draws the row through `show` and counts the two `n/a` pills while `row`/`no TTL`/`64 B`/`listpack` stay. |
| 9 — countdown boundaries | `Left(0)` → `expired`, `elapsed == ms` → `expired`, `60_000` → `1m 00s`, `3_599_000` → `59m 59s`, `3_600_000` → `1h 00m`. |
| architecture — dead branch in `length_text` | removed. |
| guidelines — `Cow`, clone-before-validate, `ms` naming, roundabout `then().flatten()`, inline `Instant` | all applied. |

## Verification

```
cargo fmt --check                                              OK
cargo clippy --all-targets -- -D warnings                    0 errors, 0 warnings
cargo test -q                                                1843 lib passed, none failed
cargo test --test live_redis -- --ignored --test-threads=1   42 passed (1 new)
cargo test --test live -- --ignored --test-threads=1         108 passed
cargo test --test uat -- --ignored --test-threads=1 redis    2 passed
cargo test --test uat -- --ignored --test-threads=1          10 passed, 3 sql scenarios FAILED
```

The three failing UAT scenarios (`sql::browsing_a_table_shows_its_first_thousand_rows`,
`sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first`) fail at
`No nodes found matching the query: By { label: "demo_shop" }` — the SQL demo database is not
loaded on the test server (`examples/seed_fixtures.rs` has not been run for SQL; the Redis `shop:*`
half is loaded, and the live header test reads it). Nothing in this card touches the SQL path; the
live SQL suite passes 108.

The release-only sort perf test did not fail in debug; nothing was touched there.

## Left open

- The refresh *loop* (F-06) re-runs the tab's console text through `Execute`, so a timed refresh
  updates the grid but not the header; the countdown keeps running from the one `PTTL` read, which
  is what "no polling" asks for. Opening and re-opening a key do re-read it (now tested).
  `src/ui/app/refresh.rs` is outside this card's boundaries.
- `kind_mark`'s per-type glyph table is not asserted: it is private, and the glyph is trivia. Its
  fallback and the empty-kind `n/a` pill are now covered through `show`.
- The UAT SQL scenarios need `demo_shop` seeded on the test server
  (`cargo run --example seed_fixtures`); not run here, it writes to the shared server.
- Boundaries still extended as in r1: `src/engine/event.rs`, `src/ui/session.rs`, `src/ui/tabs.rs`,
  `src/ui/app/events.rs`, `src/ui/mod.rs`.

## Files touched (r2)

`src/kv/protocol.rs`, `src/kv/reply.rs`, `src/kv/worker.rs`, `src/ui/app/tests/redis.rs`,
`src/ui/key_header.rs`, `tests/live_redis.rs`.

## Commits (branch `kanban/Y-39`, not pushed)

```
ed5a47b Y-39: review r2 — one pipeline proven, a real NOPERM login, refresh and stale headers
```

KANBAN-DONE Y-39
