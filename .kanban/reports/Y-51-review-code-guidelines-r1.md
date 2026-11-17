# Y-51 review — code-guidelines, r1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green.

## Findings
- src/ui/conn_tree.rs (test `a_folder_longer_than_the_panel_draws_its_viewport_and_scrolls_to_its_last_profile`) — the assert "the panel opens on the top of the folder" is written twice, with the `laid_out` query between them — dead duplicate; drop the second.
- src/ui/conn_tree.rs `Panel::show`, per-frame `format!("{} {}", icons::FOLDER, folder.name)` — one `String` per folder per frame on the hot path the card is about — minor; could be cached in `Folder` at build time. Taste-level at realistic folder counts.

## Not findings
- Listing rebuilt only on filter/revision/count change; clones only on rebuild. Borrowing of `profiles`/`folders` is clean; no `#[allow]`, no dead code otherwise.

VERDICT: accept
KANBAN-DONE Y-51
