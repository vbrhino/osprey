# Q-17 review — code-guidelines (r1)

Checked: `git diff build...HEAD`. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean; tests pass. The brief refers to a `## Standards` section that is not in it, so I judged against idiomatic Rust and the facet list.

Findings (all minor):

- src/ui/app/view.rs:186 — `self.databases.get(&profile_id).cloned().unwrap_or_default()` clones the whole `Vec<String>` every frame — a borrow fits, or take the list out only when the picker needs it. Per-frame allocation on the draw path.
- src/ui/app/view.rs:~345 (`show_panels`) — builds a `HashMap<i64, String>` of current databases every frame, and the closure clones each `String` again when the tree asks. Pass a borrowing lookup (`Option<&str>`) instead. Same hot-path allocation.
- src/ui/app/panels.rs:~25 (`profile_colours`) — rebuilds a `HashMap` of every profile's colour every frame in `show_editor`. A direct `profiles.iter().find(..)` per tab in the closure costs no allocation.
- src/ui/app/connection.rs:~360 (`show_delete_question`) — `profile.name.clone()` every frame while the modal is open. A borrow would do if the delete is applied after the modal closure ends. Taste-level.
- src/ui/app/connection.rs:~356 — `self.profiles.iter().find(..)` repeats `saved_profile`, which exists in this same file. Use `self.saved_profile(id).map(|p| p.name.clone())`.
- src/ui/app/connection.rs `delete_modal` buttons — the `if / else if / else` returning `Option<bool>` is fine. `Some(true)` / `Some(false)` for yes/no is a bool in an `Option`, which reads worse than a two-variant enum. Taste-level.

No `#[allow]`, no dead code left behind (`ProfileManager`, `apply_action`, `send` and `show_connections` are gone), and no unwraps added.

VERDICT: accept
KANBAN-DONE Q-17
