# Q-06 review — architecture, round 1

Checked: `git diff build...HEAD` (view.rs, tests/connection.rs, tests/mod.rs); `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.

Scope: only `src/ui/app/view.rs` and its tests change; no other module, Cargo.toml, lib.rs or mod.rs. Uses the signatures architecture.md lists (`theme::pill`, `profile_color`). No threading change; no new abstractions.

Findings:
- src/ui/app/view.rs:147 — `self.connected.clone()` clones the whole `Profile` every frame — only to dodge the borrow of `self` before `toggle_confirm_writes`; borrowing `self.connected.as_ref()` and ending it before the toggles would avoid it. Taste, not a defect.
- src/ui/app/view.rs:152 — database is a plain label; the "database selector" in architecture.md is Q-17 (out of scope), so correct as is.

VERDICT: accept

KANBAN-DONE Q-06
