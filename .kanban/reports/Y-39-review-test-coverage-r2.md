# Y-39 review r2 — test-coverage

Ran `cargo test -q` (1843 passed, live tests ignored, live_redis compiles) and clippy `-D warnings`: clean. Live tests not run (no server).

## r1 findings

1. Vacuous per-frame test — fixed. Test renamed and now ships `Ttl::Left(300_000)` and asserts `expires in 5m 00s` still drawn after 3 frames with no `ReadKey` sent. It now catches a frozen pill, and the no-re-ask assertion rides along.
2. Refresh untested — fixed. `refreshing_a_key_reads_its_header_again_and_replaces_the_row`: header cleared on restart, one `ReadKey` from `Start`, new figures drawn, old ones absent.
3. One pipeline unproven — fixed. `header_pipeline` extracted; `the_header_reads_go_out_as_one_pipeline_in_the_order_they_are_parsed` checks the packed buffer: four `*` command headers, HLEN/PTTL/MEMORY USAGE/OBJECT ENCODING in order, three for an uncounted type. It also pins `ignore_errors`-independent ordering. (`ignore_errors` itself is covered by 4.)
4. `ignore_errors` mechanism — fixed (live, ignored): `a_login_that_may_not_weigh_a_key_still_gets_the_rest_of_its_header` uses a real ACL user without `MEMORY`/`OBJECT`; asserts length/ttl answered, memory/encoding `None`, value still read. Cleans the user up at the end. Caveat, not a defect: the ACL grant has no `+GET`/`+TYPE`-adjacent extras beyond what the read needs; if the worker's connect handshake needs another command the test fails loudly on the live run, not silently.
5. Single-slot refusal — fixed. Second case refuses PTTL and OBJECT ENCODING around answered count/memory slots.
6. App-level TTL wiring — fixed. The countdown test draws `expires in 5m 00s` through `show_results`.
7. Stale `query_id` — fixed. `a_header_of_a_read_the_tab_replaced_does_not_replace_the_row` ships the header after the tab started a new read; asserts the header stays `None` and nothing is drawn.
8. Helper coverage — fixed. Upper-case kind, list/zset/stream/unknown, `0 B`, 60 s / 3 599 s / 3 600 s boundaries, and the unknown-type pills drawn via `show` (`n/a` twice, the kept figures present, a known type shows none).
9. `Ttl::Left(0)` and `elapsed == ms` — fixed.
10. Trivia/live ttl text — noted as no-action in r1; unchanged.

## New defects from the fixes

None found. The `key_header` refactor (`split_first`) is covered by the order and refusal tests, including the uncounted-kind path.

VERDICT: accept

KANBAN-DONE Y-39
