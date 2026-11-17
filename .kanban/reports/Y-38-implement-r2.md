# Y-38 — implement report (round 2)

Round 1 is on the branch (`34e0089`…`10bd2c3`); this round is `ea9b0c8`, the r1 review findings.
Architecture and code-guidelines accepted r1; test-coverage asked for rework.

## test-coverage (verdict: rework)

| gap | what I did |
|---|---|
| 1 `next_page` untested by the default suite | moved it from `kv/worker.rs` to `kv/reply.rs` as `pub fn next_page(kind, from, reply, total, entries)` — it is a paging decision over a reply, next to `scan_cursor`/`page_end_id`/`page_entries`, and it is now a public function, so the table test does not touch a private helper. New test `the_next_page_starts_where_this_one_left_off`: 12 cases — hash cursor 17 → `Scan(17)`, set cursor 0 → `None`, list window of exactly `total` → `None`, list full window of 2 500 → `Index(1000)`, short window before the end → `None`, `total: None` with a full window → `Index(1000)`, zset `Index(1000)` → `Index(2000)`, zset at its count → `None`, stream full page → `Stream("0-0")`, stream short page → `None`, string → `None`, unknown kind → `None`. Mutation-checked: `next < total` → `next <= total` fails the "exactly 1 000 of 1 000" case; `entries >= PAGE_ENTRIES` → `>` fails the "1 000 of 2 500" case. |
| 2 `ResultStarted` only for the first page asserted nowhere | live helper `set_opens(events)` counts the `ResultStarted` events of a read; the hash, list, stream, set and zset live tests assert `1` for the first page and `0` for every page after it. Mutation-checked: `if opens` → `if true` in `kv::worker::read_key` fails all five live paging tests. |
| 3 `start()` reset of `shown`/`total` unasserted | the tabs test now asserts `shown == 0` and `total == None` after `start()`, next to `next == None`. Mutation-checked: dropping `key.shown = 0` fails it ("a fresh read counts its entries from none"). |
| 4 live list test never checked the first page is 1 000 | `assert_eq!(page.len(), PAGE)` on the first page (`const PAGE: usize = 1_000` in the suite). Mutation-checked: `PAGE_ENTRIES = 500` fails it ("a list of 2500 shows a thousand"). |
| 5 no live test for a set or a zset | `a_big_set_is_read_in_pages_that_together_hold_every_member_once` (`SADD` 2 500, `SCARD` total, `entries == page rows` so a page counted as pairs fails, every member exactly once) and `a_big_zset_pages_its_windows_with_each_score_by_its_member` (`ZADD` 2 500, `ZCARD` total, entries counted as members not cells, member and score in one row, 3 windows, every member once, and each member carries its own score). Both under `osprey-test:*`, deleted after. |
| 6 `key_status` edges | `a_string_of_exactly_a_mebyte_is_not_announced_as_cut` (total = 1 MiB → the ordinary status line, no "first 1 MiB") and `a_key_page_without_a_total_says_nothing_about_it` (`total: None` → rows arrive, ordinary status line). Mutation-checked: `>` → `>=` fails the first; `key.total?` → `unwrap_or(0)` fails the second (status drew `3 of 0`). |
| 7 a failed `Load more` page | `a_page_that_fails_leaves_its_rows_and_its_cursor_on_screen`: page 1 with `Scan(42)`, click `Load more`, `QueryFailed` for that query → the set still holds its 3 rows and `Load more` is still offered. Mutation-checked: `start_query_in_tab(profile_id, more)` → `false` (a page run that clears the tab) fails it. |
| 8 unknown kind at app level | `a_key_of_an_unknown_kind_is_read_as_its_type`: a key the scan reported with no kind is sent as `ReadKey { key: "mystery", kind: "", from: Start }` — not guessed into a read. |
| 9 `page_entries` test fed a zset reply as a list | that case is gone; the test now counts a real `LRANGE` reply (3), an `SSCAN` page behind a cursor (2) and a `Value::Set` reply (2), beside the hash/stream/zset cases. |

## code-guidelines

| finding | what I did |
|---|---|
| `length_command` doc said it gives `""` | doc now says it returns `None` for a type with no count to give. |
| `read_key` cloned the whole `KeyTab` | it borrows the tab and clones only `key`, `kind` and `next` — the three the command takes. |
| `open_key_tab` one clone too many | `editor_text.clone_from(&command)` first, then `set_text(command)` moves it. |
| `page_entries` lowercased `kind` twice | one `to_ascii_lowercase`, both `matches!` on it. |
| `next_page` read as `.then(…).flatten()` | `if !full { return None }` then the `is_none_or`/`page_end_id` arms. |
| `key_status` literal "1 MiB" duplicated `MAX_VALUE_BYTES` | `pub const MAX_VALUE_LABEL: &str = "1 MiB"` in `kv/reply.rs` next to `MAX_VALUE_BYTES`; the status line formats `first {MAX_VALUE_LABEL} of {total}`. |

## architecture

| finding | what I did |
|---|---|
| `.kanban/architecture.md` still listed the two-arg `view_command` and the unbounded reads (l. 853, 977) against the paged text at l. 1572 | the key-tree bullet now names the paged reads (`STRLEN`+`GET`/`GETRANGE`, `HSCAN`/`SSCAN COUNT 1000`, `LRANGE`/`ZRANGE` windows, `XREVRANGE`, `TYPE`) with the cursor/window continuation and the `<shown> of <total>` line; the fixed-interfaces block now carries `view_command(key, kind, from)`, `string_read`, `length_command`, `next_page`, `PAGE_ENTRIES`, `MAX_VALUE_BYTES`, `enum KeyCursor`, `KvCommand::ReadKey` and `Event::KeyPage`. Same practice as Y-30 r2, which carried its changed signatures into the same block. |
| a string tab's editor shows `STRLEN k`, not the value read | left as the card states (`STRLEN` first); the value command is the worker's `string_read`. Noted, not changed. |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

FMT OK, clippy clean under `-D warnings` (0 errors, 0 warnings), **1833 lib tests + all integration
suites pass, 0 failed** (5 tests added to the default suite this round). The release-only sort perf
test did not fail in debug; nothing touched there.

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='…' \
  cargo test --test live_redis -- --ignored --test-threads=1        → 38 passed, 0 failed
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='…' \
  cargo test --test live -- --ignored --test-threads=1              → 108 passed, 0 failed
```

Live Redis is 38 (2 new: set, zset). Every live key is `osprey-test:*` and deleted at the end of its
test; `shop:*` is untouched. `tests/live_es.rs` and `tests/uat` were not run: the card touches
neither Elasticsearch nor the UAT harness.

## Left open

1. **Refresh (F5) of a key tab** re-runs the command in its editor — `HSCAN k 0 COUNT 1000` — through
   `Execute`, so it shows the first page and offers no `Load more`. Re-opening the key from the tree
   pages again. `src/ui/app/refresh.rs` is outside the card's boundaries; one line in `send_refresh`
   ("a key tab re-reads through `ReadKey`") plus a test would close it.
2. A page re-asks the count command (`HLEN`/`SCARD`/`LLEN`/`ZCARD`/`XLEN`), so the total stays fresh;
   that is one extra cheap command per page.
3. Index windows (list, zset) and stream ids are read against a key that may change between pages: a
   member added mid-scan can come twice or not at all. Inherent to `LRANGE`/`ZRANGE` windows, as the
   architecture review noted; scans (hash, set) never repeat or skip within one scan.
4. Appending pages to one set is still capped by the app's existing `append_limit`; past it the tab
   fails with `result too large`, as a big SQL result does today.

KANBAN-DONE Y-38
