# Q-20 — implement report (round 1)

Branch `kanban/Q-20`, commit `9d2d8e7`.

## What changed

| File | Change |
|---|---|
| `src/kv/reply.rs` | new: `shape(args, reply) -> ResultSet` and `view_command(key, kind) -> String`, plus private helpers (`array_set`, `pairs_set`, `map_set`, `list_set`, `stream_set`, `stream_entry`, `one_value_row`, `push_cell`, `write_value`, `write_nested`, `write_bytes`, `columns`, `arg_is`, `has_arg`) and 14 tests. |
| `src/kv/mod.rs` | `pub mod reply;` |

Nothing else touched; no new dependency, no public item beyond the two in `architecture.md`.

## How the shaping works

- `shape` dispatches on the reply kind: `ServerError` → empty `ResultSet` (no columns, no rows — the worker reports it); `Attribute` → its `data`; `Array` → layout from the command; `Set`/`Push` → list; `Map` → pairs; everything else → one `value` row (nil leaves that one cell NULL).
- Layout of an array: a `WITHSCORES` argument anywhere after the key → `member`,`score`; `HGETALL`, or `CONFIG GET` → `field`,`value`; `XRANGE`/`XREVRANGE` → `id`,`field`,`value` with one row per field pair of every entry; anything else → `#`,`value` with a 1-based `#`.
- Cells go in through `ResultSet::push_cell`; nil and a missing pair value are NULL. A nested array/set/map inside a value is one line of text (`[a, b]`, maps `[k: v]`, nil inside a line is `(nil)`).
- Bulk strings and big numbers are written as text when the bytes are UTF-8; otherwise every byte that is not printable ASCII becomes `\xHH` — no panic on invalid UTF-8.
- Column `type_name` is set only where sorting has a meaning: `#` → `int`, `score` → `float`; the rest empty (`ValueKind::Other`, text compare). The grid never shows it.

## Acceptance criteria → tests

- scalars / nil → `a_nil_reply_is_one_null_cell`, `scalar_replies_fill_one_value_cell` (bulk, simple, OK, int, double, bool as 1/0, verbatim, big number).
- error reply not shaped → `an_error_reply_is_not_shaped` (built with `redis::parse_redis_value(b"-ERR …")`, the only way to get a `ServerError` — its constructor is `pub(crate)`).
- `HGETALL` flat array and RESP3 map → `hgetall_reads_as_fields_and_values`; `CONFIG GET` → `config_get_reads_as_fields_and_values`; `WITHSCORES` in any case → `a_withscores_argument_reads_as_members_and_scores`; a key literally named `WITHSCORES` must not relay the list → `a_key_named_withscores_keeps_a_list_a_list`.
- `XRANGE` one row per field, nil value → NULL → `xrange_gives_every_field_its_own_row`; odd pair keeps its row → `a_trailing_field_without_a_value_keeps_its_row`.
- other arrays and sets 1-based → `other_arrays_and_sets_are_numbered_from_one`; nested as one line → `a_nested_array_becomes_one_line_of_text`.
- non-UTF-8 → `bytes_that_are_not_utf8_show_hex_escapes` (also pins that valid UTF-8 with non-ASCII stays readable).
- `view_command` per type, unknown → `TYPE` → `view_command_reads_each_type_its_own_way`; key through `quote_arg` → `view_command_quotes_a_key_that_needs_it`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy clean with `-D warnings`, `740 passed; 0 failed; 5 ignored` in the lib suite (14 of them `kv::reply`), integration suites green.

Mutation checks (each reverted after running): `#` 0-based → 2 tests fail; `view_command` without `quote_arg` → 1 fails; stream `chunks(2)`→`chunks(1)` → 1 fails; dropping the UTF-8 fast path → 1 fails; `has_arg` scanning from the command name instead of after the key → 1 fails (that one was found by the test while implementing).

## Decisions and open points

- **`WITHSCORES` is searched after the key** (`args[2..]`): the command name and the key can never be an option, so `LRANGE WITHSCORES 0 10` stays a `#`,`value` list.
- **A map reply is always pairs**, whatever the command; `WITHSCORES` still renames the columns to `member`,`score`.
- **A stream entry without fields** (malformed, or an entry that is not an array) still gets one row: its id and two NULL cells, so nothing is silently dropped. Untested on purpose — no Redis reply produces it.
- **`Value` is `#[non_exhaustive]`**, so `write_value` ends in a `Debug` fallback arm for reply kinds redis 1.8.1 does not name; `shape`'s catch-all already covers them.
- **Bool prints `1`/`0`**, the same as a SQL `bit` cell, so the grid and its sort treat both alike.
- Open for review: `score` gets `type_name` `float` so Q-25's local sort compares scores numerically; `value` stays untyped (mixed content), which sorts as text.

KANBAN-DONE Q-20
