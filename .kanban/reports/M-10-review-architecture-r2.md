# M-10 review — architecture (r2)

Scope: `git diff build...HEAD` touches only `src/ui/editor.rs`. Public signatures match `architecture.md`; `use std::ops::Range` writes the same types. No new dependency, trait or generic. `run_request` is a private, pure helper that lets the r1 bug be tested without a window, so it is not over-engineering.

r1 finding resolved: `show` now keeps the `bool` from `consume_shortcut` and returns `Some(sql)` only on Cmd/Ctrl+Enter with non-blank SQL (`src/ui/editor.rs:52-71`). The shortcut is consumed before the `TextEdit`, so no newline is inserted. The UI stays non-blocking and does not touch channels.

Checks with an isolated `CARGO_TARGET_DIR`: `fmt --check`, `clippy --all-targets -D warnings` and `test` all pass (49 passed, 1 ignored; 8 `ui::editor` tests).

## Findings

- Process, not this card: `.cargo/config.toml` sets `target-dir = ~/.cache/mssql-ui-target`, which every worktree shares. With that dir, `cargo test` here ran a test binary built from another worktree. It listed `db::protocol` tests that don't exist on this branch and none of the 8 `ui::editor` tests, yet still reported "ok". — Verify logs from parallel cards can pass on code that isn't the card's. The overseer should verify with `CARGO_TARGET_DIR` set per worktree.

VERDICT: accept
KANBAN-DONE M-10
