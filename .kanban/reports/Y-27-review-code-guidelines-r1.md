# Y-27 review — code-guidelines, round 1

Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` green (1665 passed). No `#[allow]` added.

Findings (all minor, none block):

- src/store/recents.rs:68 — `now_ms()` is a third copy of the clock (also `src/ui/app.rs:845`); `history.rs` takes `now_ms` as a parameter instead — `touch_object` could do the same (testable without a real clock; the store test then asserts exact times instead of `> 1_000`).
- src/ui/explorer.rs:48 — `DAY_MS` redefined (same value in `src/store/history.rs:15`, `src/ui/history.rs:30`) — one shared constant.
- src/ui/explorer.rs `age_text` — allocates a `String` per row per frame for `today`/`yesterday` (tree is redrawn every frame); return `Cow<'static, str>`.
- src/ui/app/panels.rs `touch_recent` — `server_name.clone()` plus a second clone into `DbKey`; build the key first and reload with `&key.server_name`.
- src/ui/app/panels.rs (reload_recents / touch_recent / next fn) — missing blank line between functions (rustfmt does not enforce; rest of file separates them).
- src/store/recents.rs `recent_objects` — stray trailing comma in `params![…, i64::try_from(limit).unwrap_or(i64::MAX),]`.

VERDICT: accept

KANBAN-DONE Y-27
