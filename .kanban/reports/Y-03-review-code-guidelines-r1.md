# Y-03 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `clippy --all-targets -D warnings` clean; `cargo test -q` 1508 passed. No `#[allow]`, no dead code.

Findings (taste-level, none blocking):
- src/ui/password_prompt.rs:62,65 — `PromptAction::Connect(String::new())` is a placeholder that `show` later overwrites with `take(&mut self.input)`; a payload that is never read invites misuse. Use a local `bool`/small enum for the click result and build `Connect(take(..))` once.
- src/ui/app.rs:903 — `use panels::{..}` sits between `mod` declarations; group with the other `use` lines.
- src/ui/app/tests/connection.rs:1043-1058 — the "editor behind" test repeats the BROKEN-push/save_profile/harness-build setup of `prompted`; reuse a shared builder.

VERDICT: accept
KANBAN-DONE Y-03
