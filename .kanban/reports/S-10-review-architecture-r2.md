# S-10 review — architecture, round 2

Checks: fmt, clippy -D warnings, tests all pass.

Round-1 findings:
- Stale/wrong typed password: fixed (cleared in `connect_failed`, on profile save with password, on delete).
- Stale `profile_error`: fixed (cleared in `answer_password`).
- Prompt open on profile delete: fixed.
- Unused `PartialEq`: fixed.
- **NOT fixed** — src/ui/password_prompt.rs:38 — `egui::Id::unique(MODAL)` still mints a new id every frame; the const doc ("so its state survives across frames") is false, and egui memory gains an entry per frame while the prompt is open. Replace with `egui::Id::new(MODAL)`.

No new defects from the fixes.

VERDICT: rework
KANBAN-DONE S-10
