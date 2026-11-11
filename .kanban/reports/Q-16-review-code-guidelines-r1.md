# Q-16 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q conn_tree` (12 pass) — all clean.

## Findings

- src/ui/conn_tree.rs:71-77 — `TreeAction::OpenKey` is never constructed or matched; Redis key tree is out of scope (Q-22). Dead variant, only hidden from the compiler because the enum is `pub`. Drop it; add it in Q-22.
- src/ui/conn_tree.rs:110-112 — `profile.folder.clone()` allocates a `String` for every folder every frame; only needed on the "New connection here" click. Borrow `&str` into the menu closure and `to_owned()` at push time.
- src/ui/conn_tree.rs:89 — `current_db: impl Fn(i64) -> Option<String>` allocates a `String` per open profile per frame (line 178 only uses `.as_deref()`). Returning `Option<&str>` would avoid it, if the app can lend one (Q-17 decision; low priority).
- src/ui/conn_tree.rs:156 — `egui::RichText::new(icons::LOCK)` is redundant; `ui.label(icons::LOCK)` does the same.
- src/ui/conn_tree.rs:113 — `format!("{} {label}", icons::FOLDER)` per folder per frame; minor, taste only.

No `#[allow]`, no `if let` chains that should be `match`, grouping reuses the existing `grouped` and `listed` is a pure, tested fn.

VERDICT: accept

KANBAN-DONE Q-16
