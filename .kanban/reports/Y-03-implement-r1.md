# Y-03 implement r1

## Root cause
- `password_prompt.rs`: `field.request_focus()` ran before `field.lost_focus()`; the request re-focuses the field, so `lost_focus()` was never true on Enter. Now Enter is read first; focus is requested only when the field lacks it and Enter was not pressed.
- App-wide handlers (editor Ctrl+Enter run, Ctrl+T/W, Ctrl+P, grid keys…) consumed keys while a modal was open. `App::ui` now holds Key events back while an egui modal layer is open (`hold_keys_for_modal`) and releases them to the modals (`release_keys`).
- `Event::ConnectFailed` kept the typed password in `session_passwords`; it now goes through `connect_failed`, which drops it.

## Files
- `src/ui/password_prompt.rs`: Connect (default) / Cancel buttons, `CONNECT`/`CANCEL` consts, Enter/Esc/click answers.
- `src/ui/app.rs`, `src/ui/app/panels.rs`: modal key guard.
- `src/ui/app/events.rs`: ConnectFailed → `connect_failed`.
- `src/ui/app/tests/connection.rs`: kittest through the App for Enter, Connect click (empty password), Cancel, Esc, editor Ctrl+Enter blocked under modal, login failure drops password and asks again.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1508 passed). Enter and guard tests fail when the fix is reverted.

## Open
- Plain-Enter completion accept in the editor is covered by the same guard (all Key events held) but only Ctrl+Enter is tested.

KANBAN-DONE Y-03
