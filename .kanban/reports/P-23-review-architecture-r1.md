# Review P-23 — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/tabs.rs` (stub → implementation). No `Cargo.toml`, `mod.rs` or other module changes. Every public signature matches `architecture.md` (`Tab` fields; `Tabs::{new, active, add, close, select, start, running, finish, pin, saved, show_bar}`). No traits, generics or extra abstractions; no threads or channels involved. `cargo fmt --check`, `clippy -D warnings` clean; 13 `ui::tabs` tests pass.

## Findings

- `src/ui/tabs.rs:187-189` — outside this facet, but a real defect of AC "double-click renames inline": `typing.request_focus()` runs before `typing.lost_focus()` in the same frame. In egui 0.37 `lost_focus` = had focus recently `&& !has_focus(id)` (`memory/mod.rs:872`), and `request_focus` sets focus immediately (`memory/mod.rs:923`), so `lost_focus()` is always false. Enter, Escape and clicking elsewhere never commit or end the rename; the box keeps stealing keyboard focus from the SQL editor every frame. Fix: request focus once (on the frame the rename starts, e.g. only when `typing.gained_focus()` is not yet true / a `just_started` flag), then check `lost_focus()`. Not covered by a test (`drawn` only checks the idle strip). Flagging for the code/test reviewers and the overseer.
- `src/ui/tabs.rs:47-48` — `Tabs` holds two private fields (`renaming`, `draft`) beyond the `tabs, active, running` listed in `architecture.md`. Private UI state needed by `show_bar`; acceptable, but `architecture.md` should list it so P-24 does not assume the struct is pure data.

VERDICT: accept
KANBAN-DONE P-23
