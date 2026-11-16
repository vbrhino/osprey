# Y-37 review — architecture (r1)

Checked: `git diff build...HEAD` (9 files), `cargo fmt --check`, `cargo clippy --all-targets -D warnings` (clean), console_strip tests (6 pass).
Scope: only `ui/` and `tests/uat` change; no Cargo.toml, lib.rs or other module touched. `.kanban/architecture.md` names no signatures for this card. No threading change (pure UI draw, no channels or DB). No new traits or generics.

Findings (minor, not blocking):

- src/ui/app/panels.rs:424 and :471 — the fold decision (`folds_console()`) is taken twice per frame, in `show_console` (panel choice) and again in `show_editor` (strip vs buffer). The two can drift if one changes. Have `show_console` pass the decision down, or draw the strip in `show_console` — one place.
- src/ui/app/panels.rs:473 — `editor.text.clone()` every frame for a read-only line. Borrow or clone only the first line.
- src/ui/tabs.rs:84/154 — `console_folded` is `pub` and, for free/table tabs, meaningless; `folds_console()` has to re-check the source to stay correct. Acceptable, but a second source of truth. Keeping the flag private (setter only on the key/index openers and the unfold) would stop outside code from setting it on a SQL tab.
- src/ui/console_strip.rs:72-82 — an extra hover-only `interact` region exists to name the command for accesskit/tests. Production code shaped for a test; small, but it is a second widget over the strip. Fine if the screen-reader goal is intended.

No defects against the card's scope or acceptance criteria.

VERDICT: accept

KANBAN-DONE Y-37
