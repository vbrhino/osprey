# F-16 implement r1

## Changed
- `src/store/settings.rs`: `Snippet {engine, abbreviation, template}`; `Store::snippets` / `set_snippets` (JSON in `app_settings`, no migration); round-trip test on a file store.
- `src/ui/editor.rs`: built-in snippets per engine, user snippets override by abbreviation; snippets listed first in the completion popup (detail "snippet"); Tab expands (popup open or closed), cursor on the first `$n` stop, later Tabs visit the next stops (stops follow typed text); no expansion in `'..'`, `".."`, `[..]`, `--`, `/* */` or after `.`. `Editor::set_snippets`. 6 tests.
- `src/ui/settings.rs`: "Snippets" section (engine, abbreviation, template, add/delete); `SettingsAction::Snippets`; `Settings::snippets/set_snippets`.
- Wiring (outside the named boundaries, minimal): `src/ui/app/ai.rs` (store the action), `src/ui/app.rs` (load at start), `src/ui/app/panels.rs` (hand to editor).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1373 lib tests passed).

## Open
- Settings UI and app wiring have no test (store round-trip and editor expansion do).
- architecture.md has no snippet signatures; public items are my own choice.

KANBAN-DONE F-16
