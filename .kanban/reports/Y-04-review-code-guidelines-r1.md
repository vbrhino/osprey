# Y-04 review — code-guidelines, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` green.

## Findings
- src/ui/profiles.rs:46 — `POSITIVE` duplicates the literal `from_rgb(0x4c,0xaf,0x50)` already at src/ui/schema_compare.rs:358 — two copies of one colour drift; share one const (e.g. in `ui::theme`). Minor.
- src/ui/profiles.rs `fields()` — clones `Profile` + two `String`s every frame just to detect a change — allocation per frame while the modal is open; compare in place (e.g. snapshot once, or use `response.changed()` of the widgets). Minor, not a hot path.
- src/ui/app/connection.rs (start_test) — the first arm `_ if profile.auth == Auth::None` in a `match (typed, profile.id)` is a guard-only wildcard; an `if`/early return reads clearer than a guard threaded through a tuple match. Taste.
- src/ui/app/connection.rs — no blank line between `}` of `show_profile_form` and the `/// Starts the connection test` doc, and none after `stored_password`; rustfmt does not enforce it but the file's other items are separated. Cosmetic.

No dead code, no `#[allow]`, no needless clones on the connect path.

VERDICT: accept

KANBAN-DONE Y-04
