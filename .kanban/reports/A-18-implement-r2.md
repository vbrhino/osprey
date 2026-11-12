# A-18 implement r2

## Changed
- `src/kv/command.rs`: new `quote_escaped` (pub(crate)): quotes an already-escaped name without escaping again; `quote_arg` = `quote_escaped(escape_bytes(..))`. `write!` instead of `push_str(&format!)`. Tests: unescape fallback, no double escape, `is_comment`.
- `src/kv/reply.rs`: `view_command` takes the tree's escaped name and uses `quote_escaped` (fixes the tree -> key tab path for binary keys and keys with `"` or `\`). Test: tree name reads back as the key bytes.
- `src/kv/worker.rs`: local `words` renamed `texts`. Tests: `glob_escape` (metacharacters, 0xff), `usage_of` with a binary key.
- `src/engine/mod.rs`: test for the Redis gate (comment + PING ok, comment + SET refused, `GET "\xff"` ok).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1337 unit tests). Live `live_redis`: 30/30 on 127.0.0.1:16379.

## Open
- `architecture.md` not edited (overseer): `parse_line` -> `Vec<Vec<u8>>`; new `escape_bytes`, `words` (pub), `unescape`, `quote_escaped` (crate).
- Literal-backslash key shows as `\\` (by design).

KANBAN-DONE A-18
