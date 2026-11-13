# Y-03 review — architecture, round 1

Scope: `git diff build...HEAD` (5 files; no Cargo.toml, lib.rs or mod.rs change). fmt and clippy `-D warnings` are clean.

Findings:

- src/ui/app/connection.rs:557 — the doc comment of `show_password_prompt` still says "Enter keeps the typed password … Esc leaves the profile unconnected". The prompt now also has Connect and Cancel buttons. Minor; the file is outside the diff, so fix it only if the card may touch it.
- src/ui/app.rs:903 — `use panels::{hold_keys_for_modal, release_keys};` sits between `mod` lines. Put it with the other `use` lines at the top, or call `panels::hold_keys_for_modal(..)` directly. Style only.
- src/ui/app/panels.rs:27 — `hold_keys_for_modal` reads `top_modal_layer()`, which is last frame's state. On the frame a modal opens, the panels still see that frame's keys. The frame before a modal closes is also affected (keys are held for one extra frame), which is harmless. The opening-frame leak is the only residual hole: the key that opened the modal is not swallowed on that frame. This is probably acceptable (the opener ran before the modal existed) but is worth a one-line comment on the function.
- Placement and shape: holding keys in `ui()` and releasing them before the modals is a small, local fix. It adds no trait, generic or new module, and it takes only `egui::Event::Key`. `Event::Text` is not held, which is correct for the focused password field. Fix at the root of the lost Enter: the unconditional `request_focus()` each frame is gone. Focus is requested only when it is lost and no Enter was pressed.
- `connect_failed` in connection.rs already existed and already drops the session password. The diff only routes `ConnectFailed` through it from events.rs, so one path does the cleanup. No duplication.
- `PromptAction::Connect(String::new())` as a placeholder, replaced by `mem::take(&mut self.input)` after the modal closure, is slightly awkward but avoids borrowing `self.input` while the closure holds it. Acceptable; no extra abstraction was added.
- Threading: no UI blocking, no channel or DB-thread change.

No defect in this facet.

VERDICT: accept

KANBAN-DONE Y-03
