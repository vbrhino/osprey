# F-15 implement r4

Rework of test-coverage r2 open findings #3 and #8.

## Changed
- `src/ui/app/tests/messages.rs`: `statistics_of_a_tab_off_screen_leave_the_results_view_alone` — Messages for a query in a non-active tab land in that tab and leave `app.tab` alone. Mutation-checked: dropping `on_screen` fails it.
- `src/db/worker.rs` (tests): `info_messages_stop_at_the_byte_limit` — pins `Collected::push_message`: a message filling the limit exactly is kept, one past it is dropped, a later one that fits is kept, then a 1-byte one past the full limit is dropped (catches `<=`→`<` and a missing `bytes +=`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1340 unit tests passed, all suites ok).

## Open
- Finding #7 (English table + German time partial parse) left as is; reviewer marked it non-blocking.

KANBAN-DONE F-15
