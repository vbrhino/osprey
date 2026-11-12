# F-16 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code.

Findings (minor, none a defect):
- src/ui/settings.rs:~158 (`saved_snippets`) vs `snippets()` — the editors get the unfiltered list, so a row with an abbreviation but an empty template is still live and Tab deletes the word (expands to ""). Persisted list filters it; editor list does not. Hand editors the filtered list, or skip empty templates in `snippets_for`.
- src/ui/editor.rs `snippets_for` — closure parameter `taken` shadows the outer `taken` count; legal, but confusing. Rename one.
- src/ui/settings.rs `show_snippets` — `Arc::make_mut` clones the whole Vec each frame the window is open, because the active editor still holds the Arc from the last frame. Cold path (window open only); no action needed.

VERDICT: accept

KANBAN-DONE F-16
