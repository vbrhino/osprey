# Y-38 — implement r1: Redis keys load in pages, never unbounded

## What landed

Every read of a key's value is bounded. `HGETALL`, `SMEMBERS` and an unbounded `GET` are gone from
the app: the only commands it sends for a value are a count, and one page.

| kind | first page | next page | total from |
| --- | --- | --- | --- |
| string | `STRLEN k`, then `GET k` (≤ 1 MiB) or `GETRANGE k 0 1048575` | none | `STRLEN` |
| hash | `HSCAN k 0 COUNT 1000` | `HSCAN k <cursor> COUNT 1000` | `HLEN` |
| set | `SSCAN k 0 COUNT 1000` | `SSCAN k <cursor> COUNT 1000` | `SCARD` |
| list | `LRANGE k 0 999` | `LRANGE k 1000 1999` | `LLEN` |
| zset | `ZRANGE k 0 999 WITHSCORES` | `ZRANGE k 1000 1999 WITHSCORES` | `ZCARD` |
| stream | `XREVRANGE k + - COUNT 1000` | `XREVRANGE k (<oldest shown> - COUNT 1000` | `XLEN` |
| other | `TYPE k` | none | — |

`PAGE_ENTRIES = 1_000`, `MAX_VALUE_BYTES = 1 << 20` (`src/kv/reply.rs`).

## How it is wired

- `KeyCursor { Start, Scan(u64), Index(u64), Stream(String) }` (`src/kv/protocol.rs`) is the paging
  position; `KvCommand::ReadKey { query_id, key, kind, from }` asks for one page.
- `Event::KeyPage { query_id, entries, total, next }` (`src/engine/event.rs`) reports where the tab
  stands after a page. `Session::apply` ignores it — paging belongs to the tab.
- `src/kv/worker.rs`: `read_key` → `read_page` → `run_line`. First page sends `ResultStarted`, then
  `Rows`, `KeyPage`, `QueryDone`; a later page sends no `ResultStarted`, so its rows append to the
  set already on screen. A page that fails midway leaves the pages before it. `ReadKey` reopens a
  lost connection like `Execute`/`Scan`/`Analyse`, and answers `QueryFailed` when there is none.
- `src/ui/tabs.rs`: `TabSource::Key(KeyTab { key, kind, shown, total, next })`. `open_key` takes the
  kind the tree reported. `continue_run` starts a query over the sets a tab already shows and drops
  its local row order (a permutation of the old rows hides the new ones); `start` clears sets and
  paging.
- `src/ui/app/panels.rs`: `open_key_tab` sends `ReadKey` instead of running a command through
  `Execute`; `read_key(profile_id, more)` continues from the tab's cursor.
- `src/ui/app/view.rs`: `Load more` under the grid while the tab has a next page and no page in
  flight; status line `<shown> of <total>`, and `first 1 MiB of <size>` for a cut string.
- `src/ui/app/run.rs`: `start_query_in_tab(profile_id, keeps_rows)` and `clear_results` are
  `pub(super)` so a page run can keep the rows of the tab.

## Tests

Unit (`src/kv/reply.rs`): bounded command per type, continuation per cursor kind, the 1 MiB string
cut, length commands, scan-page shaping, list windows numbered from the window start, entry counting
per reply shape, and the read-only gate accepting every page command.
Unit (`src/ui/tabs.rs`): a page run keeps sets and cursor and drops the stale order; a fresh run
clears both.
Unit (`src/ui/app/tests/redis.rs`): opening a key sends `ReadKey` (not `HGETALL`); the status line
and `Load more` through the last page; the second page continues from the cursor and appends to the
same set (1 set, 5 rows); a cut string says `first 1 MiB of 3145728`.
Unit (`src/kv/worker.rs`): `ReadKey` without a connection answers `QueryFailed`.
Live (`tests/live_redis.rs`, all `osprey-test:*`, deleted after):

| test | catches |
| --- | --- |
| `a_big_hash_is_read_in_pages_that_together_hold_every_field_once` | a first page that is the whole hash, a field shown twice, a field never shown |
| `a_big_list_pages_its_windows_to_the_end` | a window that starts over, a `#` that counts from 1 per page |
| `a_big_stream_pages_below_its_oldest_entry` | a range that repeats the last entry or skips entries |
| `a_three_mebyte_string_shows_its_first_megabyte_and_its_size` | a 3 MiB value read whole, or cut without saying so |
| `a_key_of_an_unknown_kind_shows_its_type` | guessing a read for an unknown kind |

Also updated: `src/ui/app/tests/console_strip.rs` and `tests/uat/redis.rs` expect
`HSCAN shop:customer:1 0 COUNT 1000` in the console strip.

## Verification

```
cargo fmt --check                                              OK
cargo clippy --all-targets -- -D warnings                    0 errors, 0 warnings
cargo test -q                                                all green (1828 lib, no failures)
cargo test --test live_redis -- --ignored --test-threads=1   36 passed
cargo test --test live -- --ignored --test-threads=1         108 passed
```

The release-only sort perf test did not fail in debug this run; nothing was touched there.
`tests/live_es.rs` and `tests/uat` were not run: the card touches neither Elasticsearch nor the UAT
harness beyond the one expectation above.

## Notes for review

- Refreshing a key tab (F5) re-runs the command in its editor — `HSCAN k 0 COUNT 1000` — through
  `Execute`, so it shows the first page and offers no `Load more`. Re-opening the key from the tree
  pages again. `refresh.rs` is outside the card's boundaries.
- A page re-asks the count command (`HLEN`/`LLEN`/…) so the total stays fresh; that is one extra
  cheap command per page.
- Appending pages to one set is still capped by the app's existing `append_limit`; past it the tab
  fails with `result too large`, as a big SQL result does today.
- A stream's next page starts below the oldest entry shown (`(<id`), so entries added between pages
  are not picked up by a tab that is paging.

## Files touched

`src/engine/event.rs`, `src/kv/protocol.rs`, `src/kv/reply.rs`, `src/kv/worker.rs`,
`src/ui/app/events.rs`, `src/ui/app/panels.rs`, `src/ui/app/run.rs`, `src/ui/app/view.rs`,
`src/ui/session.rs`, `src/ui/tabs.rs`, `src/ui/app/tests/redis.rs`,
`src/ui/app/tests/console_strip.rs`, `tests/live_redis.rs`, `tests/uat/redis.rs`.

## Commits (branch `kanban/Y-38`, not pushed)

```
10bd2c3 Y-38: a page appends to the set on screen and drops the stale local order
598f331 Y-38: live tests for paged reads of a big key
452ea22 Y-38: tests for the paged read on the tab and its commands
34e0089 Y-38: paged key reads on the Redis thread and the tab
```

KANBAN-DONE Y-38
