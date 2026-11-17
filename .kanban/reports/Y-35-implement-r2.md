# Y-35 — Pulsar topic page: messages tab (implement, round 2)

Branch `kanban/Y-35`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-35`.
Round 2 continues the 7 commits of round 1 (`cf7dd90`…`383fe67`); nothing was started over.
New commit: `3bf52cb` "Y-35: the grep is searched once per list, and its rows follow a window that fills".

## What changed this round, by file

**`src/pulsar/messages.rs`** — new `Filter`: the rows of a message list a grep leaves, kept between
the frames that draw the list. It recomputes only when the grep changes or the list changed — another
number of messages, or another last message. `matches` no longer carries the "grepped on every frame"
note; the searching is what moved.

**`src/ui/tabs.rs`** — `TopicTab` holds a `filter: Filter`; `open_topic` starts one, `Tabs::start`
replaces it with the messages of a read that starts over.

**`src/ui/topic_view.rs`** — `show_messages` asks `tab.filter.rows(&tab.messages, &tab.grep)` instead
of building a `Vec<usize>` of matches every paint; the import of `Filter` moved to the test module
(it is only needed there); `show_list` takes the kept slice without a borrow of a borrow. New test
`a_grep_follows_the_message_that_replaces_a_full_window`.

**`tests/live_pulsar.rs`** — the page helper builds its `TopicTab` with `filter: Filter::default()`.

## Findings from the r1 reviews, and where they stand

Code-guidelines r1:

| # | Finding | State |
|---|---|---|
| 1 | grep allocates per message per frame | `Filter` (this round) + the non-copying `holds`/`begins` (commit `383fe67`) |
| 2 | walks loop on the raw count | `walk` passes `ask.count()` down (commit `10ac691`) |
| 3 | two identical match arms in `Ask::count` | merged arms (commit `10ac691`) |
| 4 | byte-by-byte payload copy | `body[..len.min(MAX_PAYLOAD_BYTES)].to_vec()` (commit `10ac691`) |
| 5 | `last = Some(message.id.clone())` per step | `walk_front` keeps `Option<Position>` from `header_position` (commit `10ac691`) |
| 6 | `failure` copies the reason to format it | parses to `Value`, borrows `body["reason"].as_str()` (commit `29ae926`) |
| 7 | ledger hop error dropped, walk ends short | `!hop.ok()` → end when `ended`, else `Err(failure(&hop))` (commit `29ae926`) |
| 8 | `show_row` clones key and id per frame | `RichText` built from `&str` (commit `10ac691`) |
| 9 | needless `count` copy around `DragValue` | `DragValue::new(&mut tab.count)` (commit `10ac691`) |
| 10 | `%Y-%m-%d %H:%M:%S` written out twice | one `MOMENT` const, used by `publish_text` and `an_hour_ago` (commit `10ac691`) |
| 11 | payload pane keyed by list index | keyed by the broker's `ledger/entry` from `header_position` (commit `10ac691`) |
| 12 | `match … None => Vec::new()` | `None => return` in `show_topic_page` (commit `10ac691`) |

Test-coverage r1: 1 (`Position::at_or_after` is used by `walk_from`), 2 (`a_walk_from_the_start_stops_
when_the_broker_repeats_its_last_message`), 3 (`a_walk_from_a_time_stops_at_the_entry_the_topic_ends_
with`, `a_walk_from_a_time_stops_when_the_next_ledger_never_comes`), 4 (hex pane test), 5
(`a_walk_cuts_a_payload_the_broker_handed_whole` — the worker reads the whole body under its 64 MiB
`BODY_LIMIT`, so `size` is the broker's and the note shows), 6 (tie order and the two-part interleave
in `messages_of_one_millisecond_keep_the_order_the_walk_brought_them`), 7 (app-level
`the_pages_read_reaches_the_broker_and_stop_frees_the_tab`: `Latest` → one `Messages` command, cancel
flag set, `QueryFailed(cancelled)` leaves the tab idle with the message it read), 9 (`selected` is
asserted after a read that starts over) — all landed in commits `4bfe2e1`…`383fe67`.

## One finding of this round, found while landing review finding 1

Caching the grep's rows on `(grep, number of messages)` is wrong for a partitioned topic: `file`
inserts a message into a window that is already full and drops the one at its end, so the count stays
and the rows go stale — the page keeps listing a message that is gone. `Filter` now also keys on the
id of the list's last message, and `a_grep_follows_the_message_that_replaces_a_full_window` fails
without it (checked by switching the key off: the replaced message is still listed and the page claims
a match that is no longer there).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
passes: 1 913 lib tests (one more than round 1), integration suites 3 / 108-ignored / 19-ignored /
1 / 42-ignored / 3 / 2 / 7 / 16, 0 failed. The two `needless_borrow`-class clippy errors that round 2
left behind (unused `Filter` import, `&kept` where `kept` is already a slice) are gone. No release-only
sort perf test exists in this tree, so nothing failed there.

Live, against the card's broker (`mssql-ui-pulsar`, `apachepulsar/pulsar:4.0.4`):

```
PULSAR_TEST_URL=http://127.0.0.1:18080 cargo test --test live_pulsar -- --ignored --test-threads=1
```
16 passed, 0 failed — including this card's `topic_messages::*` and
`topic_message_page::the_page_shows_the_newest_messages_and_grep_keeps_the_one_holding_it`.

The broker had to be rebuilt before it passed: topics left by the round-1 run were stuck in BookKeeper's
"Topic is already fenced" state, so `TestTopic::new`'s DELETE answered 500 and its PUT 409 (four tests
failed on topic creation, one hung in DELETE). `docker restart` did not clear it; `docker rm -f` plus
`docker run -d --name mssql-ui-pulsar -p 127.0.0.1:18080:8080 -p 127.0.0.1:16650:6650
apachepulsar/pulsar:4.0.4 bin/pulsar standalone` (the container has no volume, so nothing but test
topics was lost) did.

Live SQL suite, though the card touches no query, run as a regression check:
`… cargo test --test live -- --ignored --test-threads=1` → 108 passed, 0 failed.

## Left open

- Test-coverage r1 finding 8 stands as the reviewer left it: the live `From <time>` test runs against a
  single-ledger topic, so the ledger hop is only proven against the mock broker.
- `Filter` decides "the list changed" from its length and its last message's id. That is exact for the
  way `file` moves a window (insert at the partition point, truncate the end) as long as one list holds
  no two messages with the same id; a read that starts over replaces the filter outright.
- Grep still filters the window the read brought, on the UI side; the broker has no grep.
- The key column reads `X-Pulsar-Partition-Key`; a broker answering only the older
  `X-Pulsar-Partitioned-Key` leaves it empty.
- Nothing pushed; `kanban/Y-35` now holds 8 commits.

KANBAN-DONE Y-35
