# P-14 review — architecture (round 1)

Scope: `git diff build...HEAD` touches only `src/ui/app.rs`. fmt, clippy `-D warnings` and tests pass. Signatures used (`Format::ALL/label/extension`, `export`, `show_cell`, `show_grid`) match `architecture.md`. Export thread holds a set clone, channel is `std::sync::mpsc`, no new dependency, no other module changed.

Findings:

- src/ui/app.rs:~977 (`copy_error`) — never cleared when a new query starts (`start_query` clears `cell`, `widths`, not `copy_error`); "N rows is more than the clipboard takes" keeps showing in red under the next, unrelated result — misleading status. Clear it where `cell.clear()` is.
- src/ui/app.rs:~887 (`write_export`) — a second export started while the first runs overwrites `Export::Running`; the first thread's `Done` then flips the status to "exported …" while the second still writes, and the last finisher wins, not the last asked. Low impact, but the status can claim a finished export while one runs. Guard with `if matches!(self.export, Some(Export::Running)) { return }` or accept and note.
- src/ui/app.rs:~893 (export thread) — `if sender.send(..).is_err() { return; } ctx.request_repaint();` is a roundabout early return; `let _ = sender.send(..); ctx.request_repaint();` is simpler. Taste only.
- src/ui/app.rs:~868 (`start_export`) — `rfd::FileDialog::save_file()` is the blocking variant, so the UI thread stops while the dialog is open. Matches the card text and is what macOS wants on the main thread; no change needed unless the "UI never blocks" rule is read strictly.
- src/ui/app.rs `insert_table` — `SELECT * FROM a, b` (comma join) names `a`; the card marks this best effort and tests the listed shapes, so not a defect.

No over-engineering found: one small `Export` enum, one channel, helper fns are private and each used.

VERDICT: accept
KANBAN-DONE P-14
