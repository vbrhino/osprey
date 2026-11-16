# Y-31 review — architecture (r1)

Checked: `git diff build...HEAD` (6 files) against `.kanban/architecture.md` ("Preferences") and the brief.
`cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q`: all clean (1718 passed).

Conformance:
- `Preferences.editor: EditorPrefs` matches the architecture signature; store API (`preferences`/`set_preferences`) unchanged. Defaults match the table (Normal, line numbers on, wrap off, Tab 4).
- No `Cargo.toml`, `lib.rs`, `mod.rs` or other-module change. No threading impact (UI-only, store read at start, write via existing `save_preferences`).
- Layout cache re-keyed on `font` and `wrap_width` as the brief asks; no new traits/generics.

Findings (non-blocking):
- src/ui/app/panels.rs:458-462 — touched although the brief's boundary lists only editor.rs, settings.rs, view.rs and tests — it is the minimal plumbing (`set_prefs` per frame), so acceptable; note it for the record.
- src/ui/editor.rs:371-374 — `tab_waits` is now true whenever the caret is collapsed, so Tab with no popup is always consumed by the editor (indent) and can no longer move focus out of it — intended by the card; mention only because it changes keyboard navigation.
- src/store/settings.rs (`TabWidth::entry`) — a one-line alias of `label`; trivial duplication, ignorable.

VERDICT: accept

KANBAN-DONE Y-31
