# F-24 implement r4 (merge build)
- `git merge build`: conflicts in `src/ui/app.rs` (mod list: kept `kill` + `messages`) and `src/ui/app/view.rs` (imports: kept `kill::grid_links` + `messages::show_messages`; dropped now-unused `follow::follows_of`, since `grid_links` wraps it).
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1420 lib tests passed).
- Open: nothing.

KANBAN-DONE F-24
