# Y-42 — implement report (round 1)

Branch `kanban/Y-42`, three commits on top of `65efa62`:
`b48a784` (the read and the drawing), `08119be` (fixture + tests), `039655b` (polish).

## What changed

**The read (`src/kv/`)**

- `reply.rs`
  - `timeline(reply)` — an `XREVRANGE` page as one row per entry: `time` (the id's ms rendered in the
    local zone, `%Y-%m-%d %H:%M:%S%.3f`), `id`, then every field name the page holds in first-seen
    order; an entry without a field leaves that cell NULL instead of shifting the rest.
  - `groups_command(key, kind)` (`XINFO GROUPS k`, streams only), `consumers_command(key, group)`
    (`XINFO CONSUMERS k g`), `stream_groups(reply)`, `stream_consumers(reply)` — read by name, so a
    RESP2 flat array, a RESP3 map and a Redis 6 reply without `lag` all land right.
  - `key_header` now reads the groups reply that follows the header replies for a stream.
- `protocol.rs` — `StreamGroup { name, pending, consumers, lag }`, `StreamConsumer { name, pending,
  idle_ms }`, `KeyHeader.groups`, and `KvCommand::KeyConsumers { request_id, key, group }`.
- `worker.rs` — a stream page is shaped as the timeline (every other type keeps `shape`); the header
  pipeline of a stream carries `XINFO GROUPS` in the same round trip; `KeyConsumers` runs
  `XINFO CONSUMERS` and answers `Event::KeyConsumers` / `Event::KeyConsumersFailed` (it reopens a
  lost connection like a scan does).
- `engine/event.rs`, `ui/session.rs` — the two new events.

**The drawing (`src/ui/`)**

- `key_view.rs` — `show_groups` (one pill per group: `billing · 1 pending · 2 consumers · 1 lag`,
  warning-coloured when `pending > 0`, the clicked one drawn selected, returns the group clicked),
  `show_readers` (the group's name, then `consumer | pending | idle`, idle as `47s`/`4m 12s`/`2h 04m`/
  `3d 04h`; `reading…` while it is on its way, the server's words when it failed), and `weak_column`
  now names the `id` of a stream read as a place, not a value.
- `tabs.rs` — `KeyTab.readers: Option<Box<GroupReaders>>` (boxed: `TabSource::Key` would otherwise
  trip `large_enum_variant`), `GroupReaders::{Loading, Ready, Failed}`, `Tabs::awaiting_readers`.
- `app/view.rs` — the groups row is drawn under the grid of a stream key tab (slot `Set(0)` only, so
  a pinned set keeps its snapshot); the value pane draws the readers above the picked cell.
- `app/panels.rs` — `read_group_readers` sends `KeyConsumers` under a fresh `readers_id`.
- `app/events.rs` — `file_readers` files the answer in the tab that asked (a stale answer is
  dropped); `append_page`/`merge_columns` widen the set by column name when a later stream page
  holds a field the first page never had, instead of appending its cells under the wrong columns.

**Fixture (`examples/seed_fixtures.rs`)** — `shop:events`: 3 entries (`type`, `order`, ids
`1700000000100-1` … `1700000000300-1`), group `billing`, one entry delivered to `worker-1` and never
acked → `pending 1, consumers 1, lag 2`.

## Tests

- `src/kv/reply.rs` — timeline (one row per entry, empty cell not shifted, id without ms); groups and
  consumers read by name incl. missing lag and the header slot; the two new commands quote key and
  group.
- `src/ui/key_view.rs` — the groups row paints `billing · 1 pending · 2 consumers · 1 lag`, exactly
  one warning pill, a click asks for that group; the value pane names the readers (and says `reading…`
  / the failure); `weak_column` for a stream `id`.
- `src/ui/app/tests/key_bodies.rs` — a stream key draws its timeline with its group pill, clicking the
  pill sends `KeyConsumers { shop:events, billing }` and the answer lands in the pane; a second page
  with a new field keeps every field in its own column.
- `tests/live_redis.rs` — `a_stream_key_opens_as_a_timeline_with_the_groups_that_read_it` (fixture:
  columns `time id type order`, newest first, time round-trips to the id's ms in the local zone,
  `billing · pending 1 · consumers 1 · lag 2`);
  `the_readers_of_a_stream_group_answer_the_group_that_was_asked_for` (`worker-1`, pending 1; a group
  that is not there answers `NOGROUP`);
  `a_stream_tab_reads_a_stream_without_touching_it` — a RESP-recording proxy: the only stream commands
  the tab sends are `XREVRANGE`, `XINFO GROUPS`, `XINFO CONSUMERS` (plus `XLEN`, the paging total the
  header read already asked for); no `XREADGROUP`/`XPENDING`/`XACK`/`XCLAIM`/`XINFO STREAM`.
  The existing big-stream paging test now reads ids from column 1, the timeline's time column being 0.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
fmt clean, clippy clean (`-D warnings`), `cargo test -q`: 1906 lib tests passed, 0 failed; the other
suites' non-ignored tests passed. The release-only sort perf test was not touched and did not fail in
this debug run.

Live suites (same worktree, fixtures re-seeded with `cargo run --example seed_fixtures`):

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
  cargo test --test live_redis -- --ignored --test-threads=1        → 46 passed, 0 failed
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
  cargo test --test live -- --ignored --test-threads=1              → 108 passed, 0 failed
```
(the card touches no SQL query; the SQL suite was run anyway after the shared `Event` change.)

## Open points

- Groups ride the header read, so they are read on open/refresh, not per page: `Load more` keeps the
  groups as the open saw them, like the TTL/memory figures above the grid.
- The AC's "only `XREVRANGE`, `XINFO GROUPS`, `XINFO CONSUMERS`" is asserted as "no other *stream*
  command": `XLEN` is also sent, as the paging total Y-38 pins.
- A stream field literally named `time` or `id` gets a second column of that name (lossless); when a
  set is widened by name, the first column of that name wins.
- The readers sit above the picked cell in the value pane; with the pane folded they are behind the
  strip, as everything else in the pane is.
- Nothing was pushed.

KANBAN-DONE Y-42
