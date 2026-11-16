# Y-29 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no needless clones (`Preferences` is `Copy`).

## Findings
- src/store/settings.rs (`Store::tree_view`, `Store::set_tree_view`) — no production caller left (app now reads/writes via `preferences()`/`set_preferences()`; only tests call them) — dead code in non-test builds; `pub` hides the warning. Remove, or reduce the tests to `preferences()`.
- src/ui/app/view.rs `show_text_size` — applies `theme::apply_size` inline in the click handler, while `save_preferences` (which also holds the text size) does not, and `App::new` applies it separately — three places must stay in step. Move the style application into `save_preferences` (or one `apply_text_size` helper) so any path that changes `text_size` lands on the style.
- src/ui/app/view.rs `show_tree_preferences`/`show_text_size` — `radio_value(...).clicked()` on the already-selected radio re-saves (five `app_settings` writes) for no change. Compare `preferences != self.preferences` in `save_preferences` and return early.
- src/store/settings.rs `set_preferences` — writes all five keys on every single change and is not transactional; a failure midway leaves a partial save. Minor; wrap in one transaction or write only the changed key.
- src/ui/app/tests/preferences.rs `under` — rebuilds the same `show_menu`+`show_panels` closure three times (also in `click`) and infers row pitch from two other labels; fragile and repetitive. Extract one frame closure.
- src/ui/app/tests/preferences.rs restart test — `remove_dir_all` runs only on success; a failed assert leaks the pid-named temp dir. Use a guard/`tempfile`.

VERDICT: accept

KANBAN-DONE Y-29
