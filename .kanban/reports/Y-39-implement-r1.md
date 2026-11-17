# Y-39 — implement r1: Redis key header: type, size, TTL, memory, encoding

## What landed

A key tab now draws one row above its value: key glyph + key name, then pills for type, length,
TTL, memory and encoding. The four figures come from one pipeline sent by the read that opens the
key; a read the login may not run shows `n/a` on its own pill and costs nothing else.

| pill | from | shown |
| --- | --- | --- |
| type | the TYPE the tree reported | glyph in the type's tone + name (`hash`) |
| length | `STRLEN`/`HLEN`/`SCARD`/`LLEN`/`ZCARD`/`XLEN` | `2 fields`, `3 items`, `118 B` |
| TTL | `PTTL` | `no TTL`, `expires in 4m 12s` (counted from the read), `expired`, `n/a` |
| memory | `MEMORY USAGE` | human bytes (`engine::health::bytes`), `n/a` |
| encoding | `OBJECT ENCODING` | weak text (`listpack`), `n/a` |

`PTTL`, `MEMORY USAGE` and `OBJECT ENCODING` join the key's count command in one `redis::pipe()`
with `ignore_errors()`, so a `NOPERM` reply comes back as `Value::ServerError` for that one slot
instead of failing the pipeline. The pipeline runs only for the read that opens the key
(`from == Start`): opening and re-opening. A `Load more` page still re-asks only its count, and
brings no header.

The countdown is not polled: `KeyHeader::read_at` stamps the read and the pill is
`ttl - read_at.elapsed()`; while a TTL is running the row asks egui to look again after a second.

## How it is wired

- `src/kv/protocol.rs`: `KeyHeader { key, kind, length, ttl, memory, encoding, read_at }` and
  `Ttl { Left(ms), Never, Unknown }` (`Unknown` = refused, or the key is gone).
- `src/kv/reply.rs`: `header_commands(key, kind)` — the count command when the type has one, then
  `PTTL`, `MEMORY USAGE`, `OBJECT ENCODING`; `key_header(key, kind, replies)` reads them back at
  the matching offset and stamps `read_at`.
- `src/kv/worker.rs`: `read_header` (one pipeline) inside `read_page`; `Page` carries
  `header: Option<KeyHeader>`; `read_key` ships `Event::KeyHeader` between `ResultStarted` and
  `Rows`. `command_of(args)` is factored out of `run_line` so the pipeline sends the same
  byte-exact arguments (a key with non-UTF-8 bytes still addresses itself).
- `src/engine/event.rs`: `Event::KeyHeader { query_id, header }`; `src/ui/session.rs` ignores it
  (it belongs to the tab).
- `src/ui/tabs.rs`: `KeyTab.header: Option<KeyHeader>`; `open_key` starts it empty and `start`
  clears it with the sets, so a fresh read never shows the previous key's row.
- `src/ui/app/events.rs`: `file_key_header` files it in the tab that ran the query.
- `src/ui/key_header.rs` (new): `show`, and the pill texts `length_text` / `ttl_text` /
  `memory_text` / `encoding_text`, `NOT_SHOWN = "n/a"`, the per-type glyph and tone.
- `src/ui/app/view.rs`: `show_key_header` draws the row at the top of the results area, i.e. under
  the console strip, for a key tab whose header has arrived.

## Tests

| test | catches |
| --- | --- |
| live `the_header_of_a_fixture_hash_says_what_it_holds_and_how_it_is_stored` | `shop:customer:1`: a count from the wrong command, `-1` shown as a countdown, an encoding guessed instead of asked |
| live `a_key_set_to_expire_in_a_minute_shows_its_time_left` | `PX 60000` read as seconds, or its `PTTL` missed: asserts 50 000–60 000 ms |
| live `a_later_page_of_a_key_brings_no_header` | a page that re-reads the header (four commands per page) or replaces the row mid-read |
| unit `the_header_replies_are_read_in_the_order_they_are_asked_for` | a type with no count read at the wrong offset: expiry in the length, weight in the TTL |
| unit `a_refused_header_read_costs_only_its_own_figure` | a `NOPERM` reply weighed as a number, or one refusal failing the whole header; also `PTTL -2` for a gone key |
| unit `the_length_pill_counts_in_the_unit_of_the_type` | one unit for every type: `118 items`, `2 items` |
| unit `the_ttl_pill_counts_down_from_the_one_read_it_was_given` | a pill that ignores the time spent (stands still) or counts under zero |
| app `the_key_header_shows_every_figure_and_n_a_for_the_one_that_was_refused` | the refused pill taking the answered ones with it, or the row not being drawn at all |
| app `the_header_of_a_key_is_asked_once_when_it_opens_and_drawn_every_frame` | a header asked per frame (a pipeline per frame) instead of per open |

## Verification

```
cargo fmt --check                                              OK
cargo clippy --all-targets -- -D warnings                    0 errors, 0 warnings
cargo test -q                                                all green (1839 lib, no failures)
cargo test --test live_redis -- --ignored --test-threads=1   41 passed
cargo test --test live -- --ignored --test-threads=1         108 passed
cargo test --test uat  -- --ignored --test-threads=1 redis    2 passed
```

The live SQL suite was run because `engine::event.rs` gained a variant; it did not need new
expectations. `live_es` and the rest of `uat` were not run: nothing they exercise changed. The
release-only sort perf test did not fail in debug this run; nothing was touched there.

## Notes for review

- Beyond the brief's boundaries: `src/engine/event.rs` (the `KeyHeader` event), `src/ui/session.rs`
  (ignore it), `src/ui/tabs.rs` (`KeyTab.header`), `src/ui/app/events.rs` (file it),
  `src/ui/mod.rs` (the new module). Same set Y-38 used for `KeyPage`; `Event` lives in
  `engine/event.rs`, and the tab is where per-query state belongs.
- `KeyHeader.key` and `.kind` echo what the tab already holds. They keep the header a self-contained
  record of one read (the live tests assert them); the row draws the name from the header.
- "on Refresh": opening and re-opening a key re-read the header. The refresh *loop* (F-06) re-runs
  the tab's console text through `Execute`, so it refreshes the grid but not the header — the
  countdown keeps running from the one `PTTL` read, which is what "no polling" asks for.
  `src/ui/app/refresh.rs` is outside this card's boundaries; if the loop should re-read the header,
  that is a follow-up.
- Type glyphs reuse the existing icon set (no new codepoints, so the `ALL` count and the Phosphor
  coverage test stand): string `CODE`, hash `TABLE`, list `LIST`, set `STACK`, zset
  `SORT_ASCENDING`, stream `BROADCAST`, unknown `KEY`.
- A key whose type the tree never learned asks no count command, so its length pill is `n/a` while
  its TTL, weight and encoding still show.
- `MEMORY USAGE` costs a read of the key's internals on some servers; it is one command per open,
  and refused logins are the normal case where it is free.

## Files touched

`src/engine/event.rs`, `src/kv/protocol.rs`, `src/kv/reply.rs`, `src/kv/worker.rs`,
`src/ui/app/events.rs`, `src/ui/app/tests/redis.rs`, `src/ui/app/view.rs`, `src/ui/key_header.rs`
(new), `src/ui/mod.rs`, `src/ui/session.rs`, `src/ui/tabs.rs`, `tests/live_redis.rs`.

## Commits (branch `kanban/Y-39`, not pushed)

```
b6a702f Y-39: the key header reads in one pipeline and reaches the tab
a986966 Y-39: tests for the header figures, their pills and one ask per open
aad02c6 Y-39: the header row above a key's value
1f59820 Y-39: name the header figures a test ships
```

KANBAN-DONE Y-39
