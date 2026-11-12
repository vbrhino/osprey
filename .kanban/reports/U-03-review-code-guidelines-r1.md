# U-03 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean. No `#[allow]`, no dead code.

- src/ui/app/view.rs `set_folded` — takes `name: &str` and does `if name == CONNECTIONS_PANEL {..} else {..}`; any other string silently folds the side panel. Stringly typed dispatch where the callers know the panel statically; use a small `Panel` enum (or two methods) and derive the store name from it. Non-blocking.
- src/store/settings.rs:8-30 — panel state stored in `db_settings.confirm_writes` under a sentinel empty `server_name`. Column name and `DbKey` type misdescribe the row; any "all settings" read must remember to skip `""`. A dedicated table or key/value row is the idiom. Non-blocking (no collision with a real server today; test covers separation).
- src/ui/app.rs:1282 — `use view::{CONNECTIONS_PANEL, SIDE_PANEL};` sits between `mod` lines; move it to the import block at the top. Non-blocking.
- src/ui/app/tests/layout.rs — the shortcut test uses literals `"connections"` / `"side"` while production has `CONNECTIONS_PANEL` / `SIDE_PANEL`; use the consts so a rename fails to compile. Non-blocking.
- src/ui/app/view.rs `set_folded` — store write failure is reported through `settings_error`, a field for the settings window's errors; the message appears wherever that is shown, not near the panel. Non-blocking.

VERDICT: accept

KANBAN-DONE U-03
