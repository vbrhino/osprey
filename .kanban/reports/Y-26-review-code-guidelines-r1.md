# Y-26 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]` added.

Findings (minor, none blocking):

- src/ui/conn_tree.rs `ScrolledTo(Option<egui::Rect>)` — the `Option` is always `Some` (only written as `ScrolledTo(Some(rect))`), so the reader's `Some(ScrolledTo(Some(rect)))` is a double unwrap and `Default` is unused. Store the `egui::Rect` directly (`insert_temp(id, rect)` / `remove_temp::<egui::Rect>`) and drop the struct.
- src/ui/conn_tree.rs `SCROLLED_TO` const and `ScrolledTo` struct carry near-identical doc comments — say it once.
- src/ui/explorer.rs `StickyHeader` pushes `label.clone()` (a `WidgetText`, a heap-allocating clone) for every database and schema header every frame, and `sticky_path` clones `part.label` again — even when nothing is pinned. Per-frame allocation on the paint path; acceptable at these sizes, but the clone could be deferred to the one pinned path.
- src/ui/explorer.rs `StickyPath::rect` — `map_or(Rect::NOTHING, ..)` covers an empty `levels`, which `take_sticky_paths` never builds (always ≥1 level). Dead branch; fine as defensive, but a `last()`-based invariant would be cleaner.
- src/ui/conn_tree.rs test `the_pinned_path_names_the_headers_above_the_rows_on_screen` — assert message string has a run of spaces inside the literal ("that              scrolled") from a missing `\` line continuation. Cosmetic; shows in failure output.

VERDICT: accept

KANBAN-DONE Y-26
