# Y-37 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q`: all green. No `#[allow]`, no dead code found.

Findings:
- src/ui/app/panels.rs:~472 — `self.tabs.active().editor.text.clone()` allocates the whole buffer every frame the strip is on screen — `show_strip` only needs `&str` and touches nothing on `self`; borrow the text (`let tab = self.tabs.active(); let folded = console_strip::show_strip(ui, &tab.editor.text, &font); if folded { tab.console_folded = false; }`).
- src/ui/console_strip.rs:~80 — `shown.as_ref().to_owned()` allocates a `String` per frame inside `widget_info` for the accesskit label — minor; only evaluated when accesskit is active (closure), so low impact. Taste.
- src/ui/app/panels.rs:~421 — `show_console` repeats the same `Panel::top(..).show(..).inner` chain in two branches; differ only by id and `resizable` — pick `(id, resizable)` with one `if`/`match` and build the panel once. Taste.
- src/ui/tabs.rs:83 — flag `console_folded` is phrased negatively in its doc ("has not unfolded") and stays `true` on a tab that became Free; harmless because `folds_console` gates on source, but a `Tab` with a stale `true` that is later reopened as Key source is not possible today. No action needed.

Only the first is a (small) idiom defect; none is a real defect that blocks.

VERDICT: accept
KANBAN-DONE Y-37
