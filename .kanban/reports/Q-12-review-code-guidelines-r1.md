# Q-12 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green. No `#[allow]`, no `unwrap`/`expect` outside tests, no new dependency, no `Cargo.toml` edit.

Findings:
- src/ui/app/panels.rs:70-80 — the `OpenTable` arm duplicates the "TableRef + select_top_sql + set_text" sequence already at src/ui/app.rs:621 — two copies drift; the arm is also behaviour beyond "the compile fix the signature change forces" (Q-24 owns it). Minor: acceptable as a stopgap, but a one-line shared helper or an empty/no-op arm is closer to scope.
- src/ui/explorer.rs:480 — `object_menu` takes `&mut egui::Ui` and is a free fn with 6 params; fine, but `star_entry` still allocates `UNSTAR.to_owned()` per menu frame (carried over unchanged, not new). No action.

No defects in this facet.

VERDICT: accept

KANBAN-DONE Q-12
