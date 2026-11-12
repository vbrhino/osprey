# A-18 implement r1

## Changed
- `src/kv/command.rs`: `parse_line` returns `Vec<Vec<u8>>` (`\xff` no longer refused). New `escape_bytes` (pub), `words` (pub, lossy text of args), `unescape` (pub(crate)). `quote_arg` built on `escape_bytes`.
- `src/kv/worker.rs`: Execute sends byte args; SCAN/Analyse read keys as bytes; MATCH pattern from the unescaped prefix; `Item.name` / analysis key = escaped key; keys sorted/deduped as bytes.
- `src/engine/mod.rs`, `src/kv/reply.rs` (test helper): adapt to byte args via `words`.
- `tests/live_redis.rs`: binary key listed escaped + `GET "\xff\xfe"`; comment + PING on read-only profile.

## Notes
- Signature change: `parse_line` (architecture said `Vec<String>`), needed for bytes. Tree names stay `String`, in the escaped (double-quote body) form; `view_command` round-trips via `quote_arg`.
- `# comment` + `PING` already worked at HEAD (engine/worker skip comments); live test pins it.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1331 unit tests). Live: `live_redis` 30/30 against 127.0.0.1:16379.

## Open
- A key containing a literal backslash now shows as `\\`.

KANBAN-DONE A-18
