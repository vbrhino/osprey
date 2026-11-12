# A-18 review — architecture, round 1

Checked: `git diff build...HEAD`, `.kanban/architecture.md`. `cargo fmt --check`, clippy `-D warnings`, `cargo test -q` pass. Live tests not run.

## Findings

1. src/kv/reply.rs:44 (`view_command`) with src/kv/worker.rs:593 — **defect** — the tree now hands out the *escaped* key name (`escape_bytes`), and `view_command` runs it through `quote_arg`, which escapes again. A tree key `\xff\xfe` (or any key holding `"` or `\`) becomes `GET "\\xff\\xfe"`, which Redis reads as the literal text `\xff\xfe`. Clicking a binary key in the tree opens another key or nothing. The AC says the tree shows binary keys escaped and typed `\xHH` works, but the tree→tab path is never covered. The live test types the escape by hand and bypasses `view_command`. Before the card, key names were raw, so keys with `"` or `\` have regressed too. Fix: `view_command` must wrap the escaped name in quotes without escaping again (e.g. a `quote_escaped` taking `escape_bytes` output; bare when safe), and a unit test `view_command(&escape_bytes(&[0xff,0xfe]), "string")` must parse back to those bytes. Keys opened from outside the tree (plain text) must still go through `quote_arg`. The two callers need to be told apart or the key kept as bytes.

2. .kanban/architecture.md:932 — signature drift — `parse_line` now returns `Vec<Vec<u8>>`, not `Vec<String>`. This is needed for the AC (a non-UTF-8 argument must be allowed), but the architecture contract is not updated, and the new public `escape_bytes`, `words` and crate-visible `unescape` are not listed. `check_read_only(&[String])` and `shape(&[String], ..)` are unchanged, so no other module changed. Record the new signatures in `architecture.md` (overseer), or state that this is accepted.

3. src/kv/worker.rs:459 — minor — `words` is built for every command, and `words[0]` then indexes it. This is safe because empty args `continue` earlier. Variable `words` shadows the imported fn `words`. Rename it (`texts`) for readability. Not a defect.

## Scope / threading
- Only `kv/command.rs`, `kv/reply.rs`, `kv/worker.rs`, `engine/mod.rs` and `tests/live_redis.rs` change, with no `Cargo.toml`, `lib.rs` or `mod.rs` edits. Fine.
- No threading changes. The scan still runs on the DB thread, with the cancel flag checked as before.
- No over-engineering: `words` is a small adapter that avoids rewriting `readonly`/`reply`. `unescape` is reused for the scan prefix, which is needed for subfolder scans of binary keys.
- Comment skipping: `is_comment` was already there. The new `check_kv_script` change just makes the gate see words. OK.

VERDICT: rework

KANBAN-DONE A-18
