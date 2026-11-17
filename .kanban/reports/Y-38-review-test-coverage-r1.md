# Y-38 review — test-coverage (r1)

fmt/clippy/test: clean (1828 passed; live tests are `#[ignore]`, not run here).

## Findings

1. src/kv/worker.rs `next_page` (~l.735) — pure branching helper with no unit test; only live (ignored) tests reach it. Untested edges: list/zset of exactly 1000 entries with `total == 1000` must give `None` (else a dead `Load more`); `total == None` path; zset continuation (no live zset test at all); stream short page → `None`; hash/set cursor 0 → `None`. Why: an off-by-one in `next < total` or `full` makes the button appear/vanish wrongly and nothing in the default `cargo test` fails. Add a table test.

2. src/kv/worker.rs `read_key` — "`ResultStarted` only for `KeyCursor::Start`" is asserted nowhere. UI tests hand-ship `ship_page_opening(..., false)` (simulating the worker) and live `read_key()` helper ignores `ResultStarted`. Why: a worker that always opens the set would start a second set on `Load more` (card: "appends to the same result set") and every test stays green. Assert in live hash/list tests that only the first read emits `ResultStarted`.

3. src/ui/tabs.rs test `a_key_page_run_keeps_its_rows_and_its_cursor_and_a_fresh_run_neither` — after `start()` asserts only `next == None`; `shown` and `total` reset not asserted. Why: a refresh/reopen that keeps `shown` yields "2000 of 2500" after re-read from page 1.

4. Acceptance "live: a list of 2 500 shows 1 000 … button disappears" — live list test asserts 3 pages and `next == None`, not that the first page is 1000 rows (it only implies it via 3 pages) nor the button; the button-disappears check exists only for a hash at UI level with synthetic events. Acceptable but weak: add `assert_eq!(first page len, 1000)` for the list.

5. No live test for a set (`SSCAN`) or zset (`ZRANGE … WITHSCORES` windows). Unit tests cover only command strings and shape of one tiny page. Why: set page counting (`page_entries` "set" path), zset pair counting (`len/2`) and zset continuation are exercised nowhere end to end; a bug yields wrong `shown of total` or skipped members.

6. src/ui/app/view.rs `key_status` — pure helper, tested only for hash (via UI) and string >1 MiB. Untested: string ≤ 1 MiB falls back to the normal status (no "first 1 MiB"); `total == None` falls back; exactly 1 MiB boundary. Why: a `>` → `>=` slip would label a value that fits whole as cut.

7. Failure of a `Load more` page (QueryFailed after `continue_run`) is untested: the rows already on screen and the `next` cursor should survive (the comment in `read_key` claims so). Why: regression would wipe the grid on a transient error.

8. Removed UI test `a_key_of_unknown_kind_is_opened_with_type`; replacement is an `#[ignore]` live test plus `view_command("none")`. Nothing in the default suite checks that the app sends `ReadKey { kind: "" }` for a key with no known kind. Minor.

9. src/kv/reply.rs test `a_page_counts_entries_of_the_key_it_read` — `page_entries("list", &zset_reply) == 4` feeds a zset reply as a list; trivia, no real bug caught. Replace with a real list reply or drop. Also no case for `Value::Set` / set type there.

## Covered well
- `view_command` per type + cursors, `string_read` boundaries, `length_command`, gate check over every generated command, `list_set` numbering, scan shaping, hash/string/list/stream live paging.

VERDICT: rework

KANBAN-DONE Y-38
