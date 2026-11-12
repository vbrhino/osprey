# A-18 review — architecture, round 2

`cargo fmt --check`, clippy `-D warnings`, `cargo test -q` pass (1337 unit tests ok).

## Previous findings
1. **Double escaping in `view_command`** — fixed. `view_command` now uses the new `quote_escaped` (src/kv/reply.rs:45), which wraps an already-escaped name without escaping it again. `quote_arg` is `quote_escaped(&escape_bytes(..))`, so plain-text callers keep the old behaviour. The only caller of `view_command` is `open_key_tab` (src/ui/app/panels.rs:139), fed by the tree's `Open` action, so only escaped names reach it. Tests `view_command_reads_back_the_key_the_tree_showed` and `quote_escaped_does_not_escape_twice` parse the result back to the exact bytes (`\xff\xfe`, `a"b\c`).
2. **architecture.md drift** — overseer-owned, no code change needed. The new `escape_bytes`, `words`, `unescape`, `quote_escaped` and the `Vec<Vec<u8>>` return of `parse_line` should be recorded there. This does not block the card.
3. **Shadowed `words`** — fixed (`texts`).

## New defects from the fix
None. Added gate, `unescape` and `is_comment` tests are consistent. The `write!` swap is behaviour-neutral. Scope is unchanged (no other modules, `Cargo.toml` or mod files).

VERDICT: accept

KANBAN-DONE A-18
