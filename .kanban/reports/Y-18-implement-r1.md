# Y-18 implement r1
- `src/ui/app.rs`: `App::start` clears `egui::Options::quit_shortcuts` after `theme::install`.
- `src/ui/app/tests/ctrl_a.rs`: `command_q_does_not_quit_the_app` — builds App via `with_env`, asserts empty `quit_shortcuts`, presses COMMAND+Q, no `ViewportCommand::Close`, menu bar still drawn.
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1593 passed).
- Open: none. Test not mutation-checked against the unfixed code.

KANBAN-DONE Y-18
