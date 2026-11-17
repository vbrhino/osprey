# Y-35 review r2 — test-coverage

`cargo test -q`: 1913 passed, 0 failed.

r1 findings:

1. fixed — `at_or_after` is used in `walk_from` (worker.rs:605); no dead helper.
2. fixed — `a_walk_from_the_start_stops_when_the_broker_repeats_its_last_message` (Earliest(5), 247:0/247:1/247:1 → 2 messages, QueryDone 2).
3. fixed — `a_walk_from_a_time_stops_at_the_entry_the_topic_ends_with` (refused entry in last ledger) and `..._when_the_next_ledger_never_comes` (messageid not past the ledger).
4. fixed — topic_view `a_payload_that_is_no_text_is_shown_as_a_hex_dump` feeds `[0xff,0x00,…]`, asserts the "hex · 5 B" label.
5. fixed — worker `a_walk_cuts_a_payload_the_broker_handed_whole` (2 MiB body → payload 1 MiB, size = whole body); BODY_LIMIT is 64 MiB, so the body reaches `message()` intact.
6. fixed — messages.rs tie-order test (~l.500) and two-part window test (~l.534).
7. fixed — app test `the_pages_read_reaches_the_broker_and_stop_frees_the_tab` (cancel flag set, QueryFailed(cancelled), tab not Running, message kept).
8. accepted as low priority, unchanged.
9. fixed — `selected` asserted after restart (tests/pulsar.rs:~728); streaming/grep split into a topic_view test.

No new defects found in the fixes.

VERDICT: accept

KANBAN-DONE Y-35
