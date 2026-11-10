# P-30 review — architecture, round 1

Scope: `git diff build...HEAD` touches only `src/ui/ai_panel.rs`. Signatures match architecture.md (`running` field replaced by `request_id.is_some()`, fine). No threading, channel or other-module impact. fmt/clippy/tests green.

## Findings

- src/ui/ai_panel.rs:~157 (`presses.ask = ….clicked() || asked_by_key`) — Ctrl+Enter bypasses `usable.ask`: while a request runs (or with blank question), the key still yields `presses.ask`, and `action()` returns `Request` for a non-blank question. Panel then emits a second Request while one runs — the exact case `running_leaves_only_cancel_usable` says must be impossible; `started()` of the second silently replaces the followed id. Fix: `asked_by_key && usable.ask` (still consume the shortcut). Add a test: Ctrl+Enter in focused box with `request_id` set returns None.
- src/ui/ai_panel.rs `Usable`/`Presses` — two identical 6-bool structs; one `[bool; N]` or reuse of `Presses` for both would do. Taste only, not a defect.

VERDICT: rework

KANBAN-DONE P-30
