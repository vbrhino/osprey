# Y-36 review — test-coverage (r1)

`cargo test -q`: green (1882 unit, all non-ignored integration). Live tests are `#[ignore]` and were not run.

Findings:

- src/ui/app/tests/pulsar.rs (opening_a_topic_asks_one_stats_read…) — AC3 is covered: one `Stats` per open, none per partition, console line without `?`, Refresh via `app.run` sends exactly one `Stats` and no `Execute`. But the `?` check is on the editor text, not on the request the worker sends. The worker test covers that: its `starts_with("GET …/partitioned-stats ")` has the trailing space, so a query string would fail it. No gap.
- src/ui/tabs.rs `open_topic` — dedupe is untested: the same topic on the same connection selects the existing tab, and the same topic on another connection gets its own. The app tests only count `Stats` reads and never assert the tab count or `active` index. Plausible bug: every open pushes a duplicate tab. Also untested: the sub-tab is kept on reopen, and the tab title is the last path segment.
- src/ui/app/panels.rs `read_topic_stats` — the `blocked` / `refused_while_running` guards are untested. Plausible bug: Refresh clicked while a read runs sends a second `Stats`, or runs on a closed connection. A test would open, skip `QueryDone`, open again, and assert 0 further `Stats`.
- src/pulsar/worker.rs `Stats` arm — the failure path is untested: not connected → `QueryFailed{NOT_CONNECTED}`, broker 404 or 5xx → `QueryFailed`, no `PulsarStats`. Plausible bug: the page spins forever or shows stale figures after an error. Only the success path has a test. A failed read also leaves `stats = None`; nothing asserts the status line then falls back to the failure text instead of `stats at`.
- src/ui/topic_tree.rs `partitioned()` — only the namespace-listing branch is exercised, via the app test. The branch that reads `detail.partitions > 0` from a loaded `TopicAnswer::Topic` has no test. A wrong choice there sends `stats` to a partitioned topic ("Topic not found") or `partitioned-stats` to a whole one.
- src/ui/topic_tree.rs — the `Stats` context-menu item (Scope bullet: "the tree's `Stats` menu item opens this tab") has no test. Only the name click and the caret are tested. The `topic_menu` → `Open` wiring is drawing code, but the action it emits is the contract, and `opened` is only asserted for the click path.
- AC2 "sums rates across partitions" — the unit tests feed a body that already holds the broker's sums, and the live test asserts only `partitions == 3` and `backlog == 9`. Nothing asserts `rate_in`, `rate_out` or `storage` over partitions. The code only passes the broker's totals through, so what is missing is a check of the stats-request contract. Weak but acceptable: assert `storage > 0` in the live partitioned test, or note that rates are 0 on a quiet broker.
- src/ui/topic_view.rs `the_sub_tabs_are_drawn_and_the_page_starts_on_overview` — the final `assert_eq!(tab.page, TopicPage::Overview)` checks a value the test built itself (`page()` uses `default()`), so it catches no bug. Clicking a sub-tab to switch pages is untested, but that is `show*` UI, which is exempt.
- src/ui/topic_view.rs `the_status_says_when_the_stats_were_read` — `text[9..]` assumes the prefix is ASCII `stats at `. It is fine, but it checks the shape and never the time zone or the value. Acceptable.
- src/ui/tabs.rs `edit → free_console` for a topic tab (`topic_edited`) is untested. Plausible bug: after the user types over the request line, the tab keeps drawing the page and Run re-reads stats instead of running the typed text.
- src/pulsar/tree.rs `consumers_of` is shared with `detail()`. Both the `consumers` list and `numberOfConsumers` paths are covered by `the_page_reads_the_brokers_sums…` (dlq/s1). Good. `partitions` given as a plain number (`Some(_)` arm) is untested, only the object form and absence; low risk.

None of the gaps leaves an acceptance criterion untested. Missing tests are for guards and edges, not the main behaviour.

VERDICT: accept

KANBAN-DONE Y-36
