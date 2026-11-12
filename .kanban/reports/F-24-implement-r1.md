# F-24 implement r1

## Changed
- `src/ui/app/kill.rs` (new): `Kill session…` entry (`kill_link`), `kill_session`, `send_kill`.
- `src/ui/app/follow.rs`: link index after the FK targets dispatches to `kill_session`.
- `src/ui/app/view.rs`: entry appended to grid links; `Asked::Kill` confirm path.
- `src/ui/app.rs`: `Asked::Kill`, `mod kill`.
- `src/ui/app/run.rs`: `blocked`, `refused_while_running`, `ask`, `override_on` now `pub(super)`.
- `src/ui/app/tests/kill.rs` (new, 4 tests), registered in `tests/mod.rs`.

## Behaviour
- Entry in the `session` cell menu of any result with `session` + `is_me` columns (Activity).
- Read-only without override: refused, status line, no dialog, nothing sent. With override: dialog (session, login, host, open tx, statement) → `KILL <id>` with allow_write; override spent.
- Own session (`is_me = 1`): no dialog, status line says so.
- Kill runs in a new tab titled `KILL <id>`, so server errors show verbatim (no Activity `needs` prefix).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1360 passed).

## Open
- "Never offered for own session": `GridLink` cannot hide per row (grid.rs outside boundary), so the entry shows on that row but is refused with no dialog.

KANBAN-DONE F-24
