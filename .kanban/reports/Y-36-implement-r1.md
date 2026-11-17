# Y-36 implement r1

## Changes

| file | change |
|---|---|
| `src/pulsar/readonly.rs` | allow-list rule for `GET /admin/v2/persistent/{tenant}/{ns}/{topic}/partitioned-stats` (the `stats` rule already covered a whole topic) |
| `src/pulsar/tree.rs` | `page_request(topic, partitioned)` — one `GET`, no query; `TopicStats`, `Subscription`, `topic_stats(topic, body, read_at)` shaping the broker's own aggregate answer |
| `src/pulsar/protocol.rs` | `PulsarCommand::Stats { query_id, topic, partitioned }` |
| `src/pulsar/worker.rs` | `Stats` runs as one query of one request: `page_request` → `Event::PulsarStats` + `QueryDone` |
| `src/engine/event.rs`, `src/ui/session.rs` | `Event::PulsarStats { query_id, stats }`, routed to the running query |
| `src/ui/tabs.rs` | `TabSource::Topic(TopicTab { topic, partitioned, page, stats })`, `Tabs::open_topic`, stats cleared when the tab's read starts over |
| `src/ui/topic_view.rs` (new) | the page: header (topic, `N partitions`, rate in/out, storage, schema pills), sub-tabs `Overview · Messages · Schema`, subscriptions grid `subscription \| type \| consumers \| backlog \| bar \| rate out`, backlog bar against the largest backlog, warning for `backlog > 0 && consumers == 0`, `partitions_text` / `rate_text` / `storage_text` /
  `stats_time` / `warns` |
| `src/ui/topic_tree.rs` | `TopicTreeAction::Open(topic)`: click on a topic row and the `Stats` menu item; `partitioned(topic)` from the listing detail |
| `src/ui/app/panels.rs` | `open_topic_tab` (tab + strip line + one read), `read_topic_stats(profile_id)` |
| `src/ui/app/connection.rs` | handles `TopicTreeAction::Open` |
| `src/ui/app/events.rs` | files `PulsarStats` into the topic tab that asked for it |
| `src/ui/app/run.rs` | running a topic tab re-reads its figures instead of sending the strip's line as a query |
| `src/ui/app/view.rs` | draws the page in the results area; status line carries `stats at HH:MM:SS` |
| `src/ui/app/tests/pulsar.rs`, `tests/live_pulsar.rs` | tests below |

## How it reads

One `Stats` command per open or refresh. The tree knows whether the topic is split, so the request is
`…/partitioned-stats` for a partitioned topic and `…/stats` for a whole one — never one request per
partition, never a query parameter. The page draws from the answer of the read that opened it; a
re-open clears the figures of the read before, and an answer of a read the tab replaced is dropped.

## Decisions

- **Refresh.** The card's "open and Refresh, one stats GET each" is implemented as: opening the topic
  (tree click or `Stats` menu) and running the tab again each send exactly one stats read. Running a
  topic tab deliberately does *not* send the strip's line as a query — that answer would shape into a
  table the page hides. The periodic Refresh menu never opens for a topic tab (it has no result sets),
  which keeps auto refresh out of scope as the card says.
- **No per-partition figures.** `TopicStats` counts the broker's `partitions` object and keeps the
  aggregate rates, storage and backlog the same answer carries; the page never reads a partition.
- **Live: where a partition's backlog lives.** A partition's own stats answer names its waiting
  messages under the subscription (`subscriptions.s1.msgBacklog`), never as a top-level `msgBacklog`;
  only the aggregate names `msgBacklog`. Summing partitions by hand live was flaky — reads of the
  partitions right after publishing disagree with each other and with the aggregate — so the live test
  asserts the aggregate's nine over three partitions instead of a hand-summed figure.
- `TestTopic` in the live suite can now create a whole topic (`partitions: 0`), give a subscription on
  every part a topic is split over, and publish through the broker's own produce endpoint.

## Tests

Unit (`src/ui/app/tests/pulsar.rs`):
- opening a topic sends one stats read, the line carries no `?`, a whole topic is asked for its own
  `stats`, opening again sends one more; running the page sends one read and no query.
- the page shows the figures of its own read (header pills, subscription row) and the status line
  dates them; waiting is not drawn as empty; a replaced read's figures never reach the page.
- `topic_tree`: clicking a topic name opens its page.
- `topic_view`: header figures, `n/a` where the broker gave nothing, rate text, backlog bar share,
  warning row, empty states, sub-tab switching, `stats_time`.
- `tree`: `topic_stats` for a partitioned and a whole answer; `page_request` carries no query.
- `worker`: one `Stats` command sends exactly one `partitioned-stats` request.
- `readonly`: `partitioned-stats` is on the list.

Live (`tests/live_pulsar.rs`, `PULSAR_TEST_URL=http://127.0.0.1:18080`):
- `the_topic_page_lists_its_cursor_and_marks_the_one_nobody_reads` — whole topic, cursor `s1` made by
  a peek, 5 published: backlog 5, 0 consumers, broker names the type, and the painted page holds
  `s1`, `0`, `5` and the warning glyph.
- `a_partitioned_topic_page_shows_its_parts_and_their_sum` — 3-partition topic, 9 published: the page
  says `3 partitions` and its backlog is the nine of all three parts.

## Verification

`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — green
(lib 1882 passed, 6 ignored; other suites green).

Live: `PULSAR_TEST_URL=http://127.0.0.1:18080 cargo test --test live_pulsar -- --ignored` — 10 passed
(2 new), the partition test run three times in a row without flaking.

Commits: `d6f0119`, `448e7fa`, `1e07ccd` on `kanban/Y-36`, not pushed.

## Open

- `Messages` and `Schema` sub-tabs are placeholders ("no messages read" / "no schema read") — Y-35 and
  Y-47 fill them.
- The live tests only touch topics named `osprey-test-*` on the scratch broker and delete them on drop.
- Nothing in `src/pulsar/*` or `src/ui/*` outside the brief's boundaries was touched; no new
  dependencies.

KANBAN-DONE Y-36
