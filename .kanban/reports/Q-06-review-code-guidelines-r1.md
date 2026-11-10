# Q-06 review — code-guidelines, round 1

Ran `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: clean.

## Findings

- src/ui/app/view.rs:147 (`let connected = self.connected.clone();`) — clones the whole `Profile` (name, folder, cfg, strings) every frame — nothing needs it: every use (pill, label, chip, `production`) is a read, and the only `&mut self` calls (`toggle_confirm_writes`, etc.) come after the last use. Borrow `self.connected.as_ref()` (as the old code did).
- src/ui/app/view.rs:~152 (`.map(|context| context.database.clone())`) — allocates a `String` every frame to dodge a borrow that does not conflict (`server` is already held as `&str` across the same span). Use `.map(|context| context.database.as_str())`.
- src/ui/app/view.rs (`read_only_chip`) — `ui.label(RichText::new(icons::LOCK))` wraps a plain `&str` in `RichText` for nothing; `ui.label(icons::LOCK)`.
- src/ui/app/view.rs (`read_only_chip`) — bare `6_u8` corner radius is the only unnamed layout number beside the new `CHIP_MARGIN_*`/`BAR_MARGIN` consts; name it for consistency. Taste only.

No dead code, no `#[allow]`; `bar_text` and its test were removed together; `environment_color` still used elsewhere.

VERDICT: accept

KANBAN-DONE Q-06
