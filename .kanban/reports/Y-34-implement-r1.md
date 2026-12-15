# Y-34 — Pulsar topic tree — implement r1

## What landed

`Tree::Topics` is a real tree: tenant → namespace → topic → cursors, modelled on
`src/ui/index_tree.rs` (`request` / `apply` / `show`).

- **Nodes and requests** (`src/pulsar/tree.rs`): `TopicNode::{Tenants, Namespaces, Topics, Topic}`
  builds the six GETs the card asks for — `/tenants`, `/namespaces/{t}`,
  `/persistent/{t}/{ns}`, `/persistent/{t}/{ns}/partitioned`, `.../{topic}/partitions`,
  `.../{topic}/stats`. No request carries a query string.
- **Partitioned topics are one row**: the namespace listing is merged with `/partitioned`, so
  `…-partition-N` entries fold into their base topic. Stats of a partitioned topic are read per
  partition (capped at 64) and summed; a bare partitioned topic's own `/stats` is a 404 on a 4.x
  broker.
- **Worker** (`src/pulsar/worker.rs`): `PulsarCommand::List { request_id, node }` →
  `Event::PulsarListed` / `Event::PulsarListFailed`. Every request passes the read-only gate
  before a socket opens.
- **Tree** (`src/ui/topic_tree.rs`): scope of the profile roots it (empty → tenants,
  `tenant` → namespaces, `tenant/namespace` → topics); filter box narrows topic names and hides
  namespaces/tenants without a match; fixed-pitch virtualised rows; caret expand/collapse, failed
  listing retried on the next expand; topic row says `N parts · backlog M` and lists its cursors as
  `backlog N · consumers M`; context menu `Copy name`.
- **Plumbing**: `TreeAsk::Topics` → `send_pulsar(profile_id, command)` in
  `src/ui/app/connection.rs`; `PulsarListed`/`PulsarListFailed` applied to the link's own tree in
  `src/ui/app/events.rs`.

## Files changed

| file | ± |
| --- | --- |
| `src/pulsar/tree.rs` (new) | +422 |
| `src/ui/topic_tree.rs` (new) | +1149 |
| `src/pulsar/worker.rs` | +170 |
| `src/ui/tree.rs` | +45 |
| `src/ui/app/tests/pulsar.rs` | +62 |
| `tests/live_pulsar.rs` | +261 |
| `src/ui/app/connection.rs` | +23 |
| `src/engine/event.rs` | +19 |
| `src/ui/app/events.rs` | +7 |
| `src/ui/conn_tree.rs` | +6 |
| `src/ui/session.rs` | +2 |
| `src/pulsar/mod.rs`, `src/ui/mod.rs` | +1 each |
| `src/pulsar/protocol.rs` | +8 |

Commits on `kanban/Y-34`: `a9ce47b`, `30e57b5`, `1daeee4`, `9d950d6`. Not pushed.

## Tests, and the bug each catches

`src/pulsar/tree.rs`
- `every_request_the_tree_builds_passes_the_gate_without_a_query` — a tree request that reaches
  the broker as a write, or carries `checkAllowAutoCreation`.
- `a_whole_topic_answers_its_stats_itself_and_a_wide_one_stops_counting` — stats asked of a
  partitioned topic's own name (404) instead of its partitions.
- `a_partitioned_topic_is_one_row_and_its_partitions_are_not_rows` — every partition listed as a
  topic of its own.
- `a_subscription_spreading_its_partitions_is_counted_once_with_its_totals` — a cursor repeated
  per partition, backlog counted once.
- `an_answer_that_is_not_the_array_the_api_promises_leaves_a_tree` — a broker answer of the wrong
  shape panicking the tree.

`src/pulsar/worker.rs`
- `a_listed_node_comes_back_with_the_brokers_names_under_it` — a listing answered under the wrong
  request id, so the tree never fills.
- `a_topic_reads_its_stats_of_its_partitions_and_sums_them` — a topic's parts and backlog read
  from the wrong endpoint.

`src/ui/topic_tree.rs`
- `the_roots_are_asked_once_and_only_their_own_answer_counts` — the roots re-asked every frame.
- `the_scope_of_the_profile_is_where_the_tree_roots` — a stale scope's answer filling the new one.
- `a_listing_answer_counts_only_for_the_node_that_asked_for_it` — an answer filed under another
  node.
- `expanding_a_namespace_lists_its_topics_once_and_sorted` — collapse/expand re-listing, topics
  in broker order.
- `expanding_a_topic_shows_its_parts_and_its_subscriptions` — parts/backlog and cursors never
  shown.
- `an_open_topic_without_subscriptions_says_so` — an open topic that looks broken when empty.
- `the_filter_narrows_the_topics_and_away_the_namespaces_without_one` — empty namespaces left in
  a filtered tree.
- `a_failed_listing_shows_its_message_and_the_next_expand_asks_again` — a failed node stuck
  closed.
- `a_long_namespace_draws_its_viewport_and_scrolls_to_its_last_topic` — 2 000 topics laid out
  row by row (no virtualisation), and the filter over them.
- `reset_forgets_the_open_rows_the_listings_and_the_filter` — the old broker's state on a new
  connection.
- `the_caret_is_named_by_what_a_click_does` — a caret whose accessibility name says the opposite
  of the click.

`src/ui/app/tests/pulsar.rs`
- `the_topic_tree_asks_its_thread_for_its_scope_and_lists_what_it_answers` — the tree's ask never
  leaving the app, or its answer filed under another engine. Found a real bug: the root pending
  check used the empty-scope key, so a scoped tree re-asked its root every frame.

`src/ui/conn_tree.rs`
- Pulsar profile row carries `icons::BROADCAST` (Y-19).

`tests/live_pulsar.rs`
- `the_tree_lists_the_topics_and_cursors_the_broker_holds` — the whole walk against a real broker:
  `public › default › osprey-test-orders 3 parts` and `osprey-test-audit › s1 backlog 0 ·
  consumers 0`. Found a real bug: `1 parts` instead of `1 part`, and cursors only appear on a
  4.x broker when the peek is done on a partition.

Live fixtures are created by the test with plain `ureq` (`TestTopic::new`, `subscribe`), never
through Osprey; `live_broker()` refuses any non-loopback `PULSAR_TEST_URL`, so no test can reach
`*.example.test`. Osprey's own code still only ever sends GETs.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- fmt: clean. clippy `-D warnings`: clean.
- `cargo test -q`: 1809 passed / 0 failed (lib), plus 3, 1, 2, 7, 16, 3, 2 passed in the
  integration suites; 180 live tests `#[ignore]`d without a broker.
- live Pulsar suite against the local broker
  (`PULSAR_TEST_URL=http://127.0.0.1:18080 cargo test --test live_pulsar -- --ignored`):
  8 passed / 0 failed — container `mssql-ui-pulsar`, `apachepulsar/pulsar:4.0.4`.
- No query is touched by this card, so the live SQL suite was not required.
- The release-only sort perf test was not run in debug; it is untouched.

## Left open

- Topic context menu holds `Copy name` only; `Browse messages` and `Stats` are the actions of
  Y-35 and Y-36 and are not drawn as dead entries.
- A topic split over more than 64 partitions (`MAX_STATS`) is shown by its part count; its backlog
  and cursors are summed over the first 64 partitions, because one request per partition would
  hold the broker thread.
- The throwaway probe file used to learn the broker's JSON shapes (`tests/probe_tmp.rs`) is
  removed; it exists only in intermediate history.

KANBAN-DONE Y-34
