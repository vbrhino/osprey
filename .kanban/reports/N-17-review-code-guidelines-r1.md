# N-17 review — code-guidelines, round 1

Scope: `git diff build...HEAD` = `src/ui/profiles.rs` (+490). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean (181 passed). No `unwrap`/`expect`, no `#[allow]`, no Cargo.toml edit, tests at the bottom, only public `grouped`/`environment_color` tested.

## Findings (all minor)

- `src/ui/profiles.rs:195,282` — `cfg.database.clone().unwrap_or_default()` every frame, written back after the grid — a `String` allocation per frame on the UI path the Standards call hot; keep a `database: String` in `Form` (filled in `Form::new`, mapped to `Option` on Save) instead.
- `src/ui/profiles.rs:289` — `format!("Delete {}?", form.profile.name)` every frame while the confirmation shows — Standards: "no formatting in the UI thread"; lay it out as `ui.label("Delete"); ui.label(&form.profile.name); ui.label("?")` or cache the text in `Form` when the confirmation opens.
- `src/ui/profiles.rs:291,304-306` — Save clones `form.profile` and `form.password` although the form closes on the same click — borrow/move over clone; `self.form.take()` and move the fields into `ProfileAction::Save` (also avoids an extra copy of the password in memory).
- `src/ui/profiles.rs:156-160,177-181` — the same `profiles.iter().find(|p| p.id == selected).cloned()` lookup twice, plus the separate `any(..)` at 129-130 — one `fn selected_profile(&self) -> Option<&Profile>` serves all three; less duplicated code.
- `src/ui/profiles.rs:413-414,438-439,458-459` — each test's bug comment runs over two lines — Standards: "named in a one-line comment above it".

VERDICT: accept
KANBAN-DONE N-17
