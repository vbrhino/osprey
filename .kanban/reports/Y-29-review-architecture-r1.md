# Y-29 review — architecture, round 1

Checked `git diff build...HEAD` against `.kanban/architecture.md` (Preferences section). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: clean.

Scope: only the card's files changed; no `Cargo.toml`, `lib.rs` or `mod.rs` edits. `Preferences`, `Store::preferences` and `Store::set_preferences` match the spec signatures (the card's fields only; later cards add theirs). `tree_view` keeps the Y-25 key. No threading change: all work is UI-side store writes. No new traits or generics.

Findings (minor, none blocking):
- src/store/settings.rs:~226 `set_preferences` — five separate upserts, no transaction; a mid-way failure leaves a mix of old and new values. Harmless today (independent keys), but it grows with Y-30..32. Wrap in one transaction if cheap.
- src/ui/app/view.rs:~384 — `RECENT` is private while its siblings (`STICKY_PATH`, `ROW_COUNTS`, `TREE`) are `pub(super)`; inconsistent.
- src/ui/app/view.rs:~419 and src/ui/app.rs:~421 — text size is applied to the style at two sites (menu and `App::new`), outside `save_preferences`. Correct now; a future setter of `text_size` must remember both.

VERDICT: accept
KANBAN-DONE Y-29
