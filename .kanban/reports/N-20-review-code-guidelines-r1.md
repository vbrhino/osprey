# N-20 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/ui/app.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (240 passed): all green. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/app.rs:285-289` (`show_panels`): `current_db` clones `context.database` into a new `String` every frame. This is the hot path the brief names. `Explorer::show` takes `Option<&str>`, and edition 2024 closures capture disjoint fields, so a borrow compiles: `self.session.context.as_ref().map(|c| c.database.as_str())`. The borrow ends before `apply_explorer_action` runs.
- `src/ui/app.rs:139` (`reload_history`): `self.history.filter().to_owned()` allocates for nothing. `self.history` and `self.store` are separate fields, and the returned entries are owned, so `let filter = self.history.filter();` borrows instead. This path is event-driven, not hot: minor.
- `src/ui/app.rs:156` (`reload_history_of_context`): clones the whole `DbKey` (two `String`s) to get around the `&mut self` borrow. That is acceptable off the hot path. Another option is to have `reload_history` take `&self.store` and `&mut self.history` (or return the result) so it can borrow. Minor; same pattern as `toggle_favorite:202-206`.
- `src/ui/app.rs:145-148` vs `169-171`: `reload_favorites` clears `favorites_error` when it succeeds, but `reload_history` never clears `history_error`. A read that fails once stays red in the status line after later reads succeed. The two reload helpers that sit side by side should treat errors the same way.
- `src/ui/app.rs` test name `a_new_connection_starts_the_tree_over_and_a_disconnect_emptyies_it`: typo, "emptyies" should be "empties".
- `src/ui/app.rs` test helper `click_at`: its doc says "A click on the filter box of the query log", but the function clicks at any `pos`. The doc comment describes the caller, not the helper.
- `src/ui/app.rs` test helper `text_rect`: the name says rect but it returns a `Pos2` (the centre). Its `expect("the filter box is drawn")` hard-codes one caller even though `wanted` is a parameter. Rename it (`text_center`) and make the message generic (`"{wanted} is drawn"`).

VERDICT: rework

KANBAN-DONE N-20
