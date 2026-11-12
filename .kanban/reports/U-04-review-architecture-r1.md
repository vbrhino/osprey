# U-04 review — architecture r1

Scope: `git diff build...HEAD` touches only `src/ui/app/view.rs` and `src/ui/app/tests/layout.rs`. No other module, Cargo.toml or mod.rs changed. No threading/DB/channel code touched. clippy `-D warnings` clean.

Findings:
- src/ui/app/view.rs:111-155 — `show_strip` signature gains `caret` param; private fn, two call sites updated, no new abstraction/trait. No finding.
- src/ui/app/view.rs:138-152 — icon/caret placed at hard-coded offsets (24.0, 28.0) from the top and font 18.0; fine at STRIP_WIDTH 28 but unnamed magic numbers. Taste only, not a defect.
- Name shown as hover tooltip only (allowed by card: "vertical or tooltip text"); accessible names `Show connections` / `Show history and AI` kept via `WidgetInfo::labeled`.
- UAT screenshot `02-both-folded.png` is not in the worktree; its acceptance criterion cannot be checked at this facet.

VERDICT: accept

KANBAN-DONE U-04
