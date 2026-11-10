# N-02 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/ui/editor.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (93 passed). No `#[allow]`, no `unwrap`/`expect` outside tests, no new deps, public surface matches `.kanban/architecture.md` (`set_text(&mut self, text: String)`). `textures_delta.clear()` in the test helpers is needed: epaint 0.37 has `impl Drop for TexturesDelta`.

Findings (minor, none blocking):

- `src/ui/editor.rs:234-239` (`drew`): `match` with a `_ => false` arm returning a bool. `matches!(&clipped.shape, egui::Shape::Text(t) if t.galley.text() == text)` says the same in one expression. Idiom only.
- `src/ui/editor.rs:273-280` (`a_blank_buffer_runs_nothing`, Ctrl+Enter half): catches the same bug as `a_press_on_blank_text_is_no_run_request` ("blank text reaches the DB thread"), which breaks the "no two tests for the same bug" rule. The click half adds coverage (`pressed || clicked` wiring); the shortcut half adds none. Keep the AC's "both ways" with a one-line comment, or drop the shortcut half.

VERDICT: accept
KANBAN-DONE N-02
