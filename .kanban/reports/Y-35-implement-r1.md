# Y-35 — Pulsar topic page: messages tab (implement, round 1)

Branch `kanban/Y-35`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-35`.
Commits: `cf7dd90`, `4bfe2e1`, `c329cf5`, `07ae8e9`.

## What changed, by file

**`src/pulsar/messages.rs`** (new) — the walk's vocabulary, no I/O:
`Ask` (`Latest` / `Earliest` / `From { at, count }`, default `Latest(50)`, count clamped to 1..=1 000),
`Position`, `Message` (id, publish ms, key, size, payload, `X-Pulsar-*` properties),
`MAX_MESSAGES` 1 000, `DEFAULT_MESSAGES` 50, `MAX_PARTITIONS` 64, `MAX_PAYLOAD_BYTES` 1 MiB;
request builders `partitions_request`, `latest_request`, `earliest_request`, `entry_request`,
`start_request` (`messageid/{ms}`), `end_request` (`lastMessageId`);
parsers `answer_position`, `header_position`, `publish_ms`, `message`, `past_the_end`, `readable`
(topic or one name per part), `file` (keeps the window in the order the `Ask` lists it), `matches`
(grep over the payload, case-insensitive).
Never builds a `/subscription/…` peek.

**`src/pulsar/worker.rs`** — `Answer` now carries status, the `x-pulsar-*` headers and the body bytes
(`send_once` reads them). New `PulsarCommand::Messages` handler and the walk: `read_messages`
(asks `/partitions` for a split topic, then walks each part), `walk`, `walk_back`
(`examinemessage?initialPosition=latest&messagePosition=k`), `walk_front`
(`initialPosition=earliest`, stops when the broker repeats its last message), `walk_from`
(`messageid/{ms}` → `lastMessageId` → `ledger/{l}/entry/{e}` forward, hopping to the ledger
`messageid/{publish+1}` names when the entries of one run out), `step`, `position`, `ended`, `ship`,
`stopped`. One request per message, each message sent as its own event the moment it is read, the
cancel flag read **between** requests only.

**`src/pulsar/protocol.rs`** — `PulsarCommand::Messages { query_id, topic, partitioned, ask }`.
**`src/pulsar/mod.rs`** — `pub mod messages;`.
**`src/engine/event.rs`** — `Event::PulsarMessage { query_id, message }`.
**`src/ui/session.rs`** — the new event is ignored by the session router (the app files it).

**`src/ui/tabs.rs`** — `TopicTab` gains `ask`, `count`, `from` (default: an hour ago), `grep`,
`messages`, `selected`; `open_topic` fills them, `Tabs::start` clears `messages`/`selected` so a new
read drops the messages of the one before.

**`src/ui/topic_view.rs`** — `show(ui, tab, reading) -> Vec<TopicAction>` with
`TopicAction::{Read(Ask), Stop}`. Messages tab: count `DragValue` (1..=1 000), `Latest`, `Earliest`,
`From` field (`YYYY-MM-DD HH:MM:SS`, refuses "… is no time" and asks nothing), grep field, `Stop`
while a read runs; virtualised list at `branch_row_height` with `publish time | key | size | id`
(id weak), payload pane beside it through `value_view` (JSON tree / text / hex) with the broker's
`X-Pulsar-*` headers as `k=v` under it, and `payload cut at X of Y` when the walk kept less than the
broker holds. A pick the grep filters out is replaced by the first row that survived it.

**`src/ui/app/view.rs` / `panels.rs` / `events.rs`** — the page's actions are applied: `Read` →
`read_topic_messages(profile_id, ask)` (one `Messages` command on the tab's connection, refuses while
a read runs), `Stop` → `request_cancel()`; `file_topic_message` files each streamed message into the
tab that is still running that `query_id`, in the order its `Ask` lists it.

**Tests** — `src/pulsar/messages.rs` (request paths, count clamping, header/id/publish-time parsing,
payload cut, end-of-walk answers incl. the 412 "total message is zero" of an empty part, window
order, grep, part naming); `src/pulsar/worker.rs` (one GET per message with the exact paths, never
the peek; a walk ends where the topic ends; stop between two requests keeps what was read and sends
no further request — a gated fake broker makes that deterministic; `From` walks forward from the
message the broker names; the ledger hop; a partitioned topic is walked part by part);
`src/ui/topic_view.rs` (rows + payload of the picked one, grep keeps/filters and the pane follows it,
the read the controls name incl. count and a refused time, Stop only while reading, cut payload,
local time parse/format); `src/ui/app/tests/pulsar.rs` (messages stream into the page while the read
runs, grep over the payload, a new read drops the old messages, answers of a replaced read don't land);
`tests/live_pulsar.rs` (new `topic_messages` + `topic_message_page` modules, 6 ignored tests, plus
`publish_payloads` / `publish_spread` on `TestTopic`).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
passes: 1 905 lib tests, plus the integration suites (3 / 1 / 3 / 2 / 7 / 16), 0 failed.

Live, against the card's broker (`mssql-ui-pulsar`, `apachepulsar/pulsar:4.0.4`):

```
PULSAR_TEST_URL=http://127.0.0.1:18080 cargo test --test live_pulsar -- --ignored
```
16 passed, 0 failed — including the 6 new ones: newest-first `Latest 3` of five JSON messages, the
page painting the picked payload as a JSON tree and `Grep agreement-42` keeping one row, `From <time>`
resolving via `messageid/{ts}` and walking forward, a walk over a short topic ending as done, a
partitioned topic walked over its parts, and a stopped walk keeping what it read.

## Left open

- Two files outside the card's stated boundaries, both minimal: `src/engine/event.rs` (the streamed
  `Event::PulsarMessage`) and `src/ui/session.rs` (one match arm so the router ignores it).
- The key column reads `X-Pulsar-Partition-Key`; a broker that only answers the older
  `X-Pulsar-Partitioned-Key` leaves it empty.
- Grep filters the window the read brought, on the UI side — the broker has no grep, and a walk of
  1 000 messages costs 1 000 requests by design.
- The live partitioned test compares the walk of the topic with the walk of its parts rather than a
  fixed count: the REST producer of the test broker puts every message on one part, so the other
  part answers 412 "total message is zero" — which is also why `past_the_end` now treats that answer
  as the end of a part instead of a failed read.
- Nothing was pushed; four commits on `kanban/Y-35`.

KANBAN-DONE Y-35
