# P-31 review — architecture (r1)

Scope checked: `git diff build...HEAD` (src/ui/app.rs, new private submodule src/ui/app/ai.rs, app/view.rs, app tests).
No `Cargo.toml`, `lib.rs`, `mod.rs` or other-module changes. Public signatures of `ui/app.rs` unchanged; AI thread via
`ai::runner::spawn`, `std::sync::mpsc` only, UI drains `try_recv()` per frame, `Shutdown` sent in `on_exit`.
The `app/ai.rs` submodule follows the existing `app/{connection,run,view,…}.rs` split; not a finding.
`cargo fmt --check`, `clippy -D warnings`, `cargo test`: green (604 passed).

## Findings

- `src/ui/app/ai.rs:112` and `src/ui/app/ai.rs:132` — the last error comes from `self.session.status`, not from the
  active tab's `Tab::status` (`src/ui/tabs.rs:35`, which `app.rs:465` sets per tab). — The tab owns its query outcome;
  the session status is the last query of *any* tab. Fail on tab A, switch to tab B, ask AI: the prompt pairs B's SQL
  with A's error and `Fix error` is enabled on B. Breaks AC "builds `ContextInput` from the active tab (… last error …)".
  The test `tests/ai.rs:213` seeds `session.status` directly, so it cannot catch this; it should set the tab's status
  and assert another tab's failure does not leak.
- `src/ui/app/ai.rs:112-115` re-implements `last_error()` (same file, :131) inline; `src/ui/app/ai.rs:28-31` and
  `:60-63` compute `local_only` twice. — Two copies of the rule that gates what reaches a provider can drift; one
  helper each (`fn ai_local_only(&self) -> bool`, call `last_error()`) keeps the enforcement and the listing on one source.

VERDICT: rework
KANBAN-DONE P-31
