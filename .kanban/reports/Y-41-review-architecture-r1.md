# Y-41 review — architecture, round 1

Checked: `git diff build...HEAD` (13 files), fmt, clippy `-D warnings`, `cargo test -q` — all green.
Scope: only the key body (`ui/key_view.rs` new, `ui/mod.rs` one line), the `ReadKey.filter` field through protocol/worker/panels, `reply.rs` shaping, `GridView.weak`. No `Cargo.toml`, `lib.rs`, or other module touched. No `.kanban/architecture.md` change needed: the Redis key paragraph already states the bodies and `SSCAN MATCH`.

Threading: UI builds a `KvCommand::ReadKey` and sends it; the filter is applied by the kv worker thread via `page_command`. The UI never blocks and the DB thread owns the client. Channels unchanged.

## Findings

- src/ui/app/view.rs:1277 / src/ui/app/panels.rs:301 — the filter box edits `key.filter` live, and `read_key` reads `tab.filter` for every page. Typing without Enter and then pressing `Load more` continues the old cursor with a new `MATCH`, and the status line already claims `matching <typed text>`. Rows on screen and the status disagree until the next Enter. Fix: keep the applied glob apart from the edited text, or have `read_key(more=true)` reuse the glob of the page on screen. Minor, not blocking.
- src/ui/key_view.rs:63 — `show_filter` returns `Option<String>` but its only caller uses `.is_some()`, and the string duplicates `key.filter`. Return `bool`. Taste.
- src/kv/reply.rs:`page_command` — builds `MATCH` for `hash` too, but only the set has a filter box. Harmless and tested; unused capability. Taste.

## VERDICT: accept
KANBAN-DONE Y-41
