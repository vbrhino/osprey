# Y-39 — Redis key header: type, size, TTL, memory, encoding

You implement card Y-39 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-39-*.md`. Nothing else on the
board concerns you.

## Goal
The key header of option R:A on the renders page.

- Live Redis: `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!'`
  (`tests/live_redis.rs`, `--ignored`). Fixture keys `shop:*` from `examples/seed_fixtures.rs`.

## Boundaries
`src/kv/*`, `src/ui/app/view.rs`, a new `src/ui/key_header.rs`, `tests/live_redis.rs`, tests.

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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Y-39 review r1 — test-coverage

Read `git diff build...HEAD`. Did not run cargo (read-only review).

## Findings

1. `src/ui/app/tests/redis.rs` `the_header_of_a_key_is_asked_once_when_it_opens_and_drawn_every_frame` — the "never per frame" half cannot fail. `show_key_header`/`key_header::show` have no access to the command channel, so no bug in this change could make a frame send `ReadKey`. The test only repeats what the type system already guarantees. The "once per open" half only asserts that `open_key` sends one `ReadKey`, which was already true before Y-39. Why it matters: the AC "asks once per open/refresh" looks covered here and is not.
2. No test for "per refresh". Refresh clears `key.header` (`tabs.rs` hunk `key.header = None`) and the next `KeyHeader` event refills it. Nothing asserts that Refresh resets the header, sends one new `ReadKey`, and then shows the new figures rather than the old ones. A bug that dropped the reset, or never reset it, passes every test. Add an app test: open, ship header A, refresh, assert the old header is gone and one `ReadKey` was sent, ship header B, assert B is drawn.
3. No test that the four reads go in one pipeline (card scope, AC 4 spirit). `read_header` could issue four `run_line` calls and every test would still pass. The live tests only check the values. At minimum, a unit test that `header_commands` is what `read_header` feeds a single `redis::pipe()` is impossible as written, because the pipeline is inline. Either extract the pipeline build into a testable fn or count round trips live (for example `INFO commandstats` or `MONITOR`).
4. NOPERM is tested only on the pure parse layer, on the `MEMORY USAGE` slot, and only through a hand-built `Value`. Nothing exercises `pipe().ignore_errors().query::<Vec<Value>>` returning a per-command error as a `Value` instead of failing the whole pipeline. That is the actual mechanism behind the AC, and it lives in `worker.rs::read_header`. If the redis crate version turned that into an `Err`, the whole header would fail and every test would stay green. Needs a live test with a restricted ACL user (`-@all +get +hlen +pttl ...` without `memory`), or a worker test over a fake connection.
5. `src/kv/reply.rs` `a_refused_header_read_costs_only_its_own_figure` refuses only `MEMORY USAGE`. A refused `PTTL` (→ `Ttl::Unknown` → `n/a`), a refused `OBJECT ENCODING` (→ `None`) and a refused count (→ `None`) are separate branches in `ttl_of`/`encoding_of`/`count_of` and have no case. The AC says "that pill only"; the test would pass if `PTTL` errors broke the other figures.
6. `src/ui/app/tests/redis.rs` `the_key_header_shows_every_figure_…` — the app-level test covers `n/a` only for memory. The TTL pill is drawn with `Ttl::Never` only, so a regression in the wiring of `Ttl::Left` or `Ttl::Unknown` into the drawn pill (for example swapped arguments) is not caught. No app-level assertion for "expires in" either. The pure `ttl_text` test covers the text, not that `show` uses it with `read_at`.
7. No test that a `KeyHeader` event for a stale or foreign `query_id` is dropped (`file_key_header` goes through `tabs.running(profile_id, query_id)`). A header from a replaced read would overwrite the new key's row. A sibling test exists for pages? If so, copy it for the header.
8. `src/ui/key_header.rs` tests: `length_text` is not tested for `list`, `zset`, `stream`, upper-case kinds (`kind.to_ascii_lowercase()` is there for a reason) or `Some(0)`. `countdown` boundaries have no case: exactly 60 s (`1m 00s`), 3 599 s versus 3 600 s (`59m 59s` / `1h 00m`), and a `div_ceil` that rolls over to the next unit. `kind_mark` (pure, per-type glyph/tone) and the empty-kind → `n/a` pill have no test; an unknown kind falling to the plain mark is stated in the doc comment and never asserted.
9. `the_ttl_pill_counts_down…` has an ordering trap: `Duration::from_secs(301)` against 300 000 ms asserts `expired`, but `Ttl::Left(0)` (PTTL 0) and exactly-at-expiry (`elapsed == ms`) are not covered. The `left == 0` branch is the only guard between the countdown and `0s`.
10. Live AC 1 (`shop:customer:1`): `header.kind == "hash"` is asserted against the value the test itself passed in (`read_key(..., "hash", ...)`), so it checks nothing. Harmless, but it is trivia. Live AC 2 asserts the raw ms range instead of the `expires in` text; acceptable only because `ttl_text` is covered separately. Fine, no action beyond noting the pill text is never produced from a live header.

## Summary

The pure formatters and the reply parser are well covered. The two behaviours the card names as test ACs are the weak spots. "Once per open/refresh" has one vacuous test, and refresh has none. "NOPERM → n/a for that pill only" is proven only on a hand-made `Value` for one of four slots, and the mechanism (`ignore_errors` pipeline) is never exercised.




