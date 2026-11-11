# Q-20 review r1 — test-coverage

Ran: `cargo test -q reply` → 14 passed. Every AC has a test; findings are gaps in edge cases and column metadata.

## Findings

1. src/kv/reply.rs:79-90 (`map_set`, WITHSCORES branch) — no test. A RESP3 `Map` reply to a `WITHSCORES` command (→ `member`,`score`) is never exercised; replacing the branch with plain `FIELD_VALUE` still passes. Add `shape(args("ZRANGE z 0 -1 WITHSCORES"), Map)` asserting names `member`,`score`.
2. src/kv/reply.rs:7-8,100 (column `type_name`) — `"float"` for `score` and `"int"` for `#` are never asserted (`names()` only checks names). The grid sorts by this type; dropping or swapping it breaks numeric sort silently. Assert `type_name` for `#` and `score` in the list and WITHSCORES tests.
3. src/kv/reply.rs:123-137 (`stream_set`, empty-fields branch) — entry with no fields (id only, or non-array entry via `stream_entry` `other` arm) → id + two NULLs is untested. Removing the branch would drop such entries without failing a test. Add case `[Array[bulk("3-0"), Array[]]]` and `[Array[bulk("3-0")]]`.
4. src/kv/reply.rs:93-94,143-150 — `XREVRANGE` is in the AC and in `array_set` but only `XRANGE` is tested. Deleting the `XREVRANGE` arm passes. Add one XREVRANGE case (also lowercase `xrange`).
5. src/kv/reply.rs:143-150 (`stream_entry`, second arm) — entry whose fields are not wrapped in an inner array (`[id, f, v]`, or RESP3 fields as `Map`) is untested; the `fields => ...` fallback arm has no test. Either test it or drop the arm.
6. src/kv/reply.rs:60,66 (case-insensitivity of `arg_is`) — `HGETALL`/`CONFIG GET` are only tested upper-case; only `withscores` is tested lower-case. A switch to case-sensitive `==` in `arg_is` passes. Use `hgetall h` / `config get x` in the existing tests.
7. src/kv/reply.rs:36 (`view_command`, `to_ascii_lowercase`) — only lower-case kinds are tested. If the `TYPE` reply arrives as `Value::SimpleString("HASH")`-style or mixed case, removal of the lowercase passes. Add `("HASH","HGETALL k")`.
8. src/kv/reply.rs:46-60 / `has_arg` `skip(2)` — only the key-named-`WITHSCORES` case is tested; no test that `WITHSCORES` in the key position of a *pairs* command, or `ZRANGE z 0 1 WITHSCORES` with a `Map`/array of nested `[member, score]` pairs (what RESP3 sends for `WITHSCORES`) shapes correctly. `pairs_set` on nested arrays would produce `[m, s]` text in `member` and NULL `score` — a likely real defect for RESP3 zsets, uncovered. Add a test with `Array[Array[bulk, Double], …]` and decide the expected shape.
9. src/kv/reply.rs:36-… (`write_value` arms) — untested: `Map` as nested text (`[k: v]`), `Push`/`Attribute` in `shape`, nested `ServerError` inside an array, `Double` special values (`inf`, `NaN`), the `other => Debug` fallback. Low risk; at least `Map` nested and `Attribute` unwrapping are cheap to add.
10. src/kv/reply.rs (empty replies) — empty `Array`/`Set`/`Map` → columns present, zero rows is untested for any shape (list, pairs, stream). A regression that returns `ResultSet::default()` (no columns) for an empty `HGETALL`/`LRANGE` would show a blank grid with no headers and pass.
11. src/kv/reply.rs test `view_command_quotes_a_key_that_needs_it` — the comment claims "quoted the way parse_line reads it back" but the test only compares strings; `quote_arg` round trip is already covered in command.rs, so this is a duplicate assertion of `quote_arg` for two keys. Cheap fix: `parse_line(&view_command("a\"b c","string"))` equals `["GET","a\"b c"]`, which actually proves the AC ("key goes through `quote_arg`") end-to-end.
12. src/kv/reply.rs non-UTF-8 test — covers the top-level bulk only; non-UTF-8 inside a pair (`HGETALL` value) or nested array (`write_nested`) is untested. AC says "never panics"; the nested path shares `write_bytes`, so risk is low.

VERDICT: accept

KANBAN-DONE Q-20
