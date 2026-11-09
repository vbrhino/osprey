# M-10 review — code-guidelines, round 2

Fix commit: `5c24595`. After touching the sources to force a rebuild, `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` all pass: 49 passed, 1 ignored. The 8 editor tests are among them.

## Round-1 findings

- Shortcut result ignored (`show` returned `Some` on every frame): **fixed**. `show` now stores `consume_shortcut` in `pressed` (`src/ui/editor.rs:53`) and returns `run_request(pressed, ..)` (`:69`). The shortcut is still consumed before `TextEdit::show`, so Cmd/Ctrl+Enter does not insert a newline.
- `String` allocated on every frame: **fixed**. `run_request` (`:30-34`) builds the `String` inside `pressed.then(..)`, so it allocates only when the shortcut was pressed.
- `std::ops::Range` written out twice: **fixed** with `use std::ops::Range;` (`:3`).
- No test for "no press, no run": **fixed**. `no_press_is_no_run_request`, `a_press_on_blank_text_is_no_run_request` and `a_press_requests_the_trimmed_selection` cover the decision without needing egui.

The fix introduces no new defects.

## Note (process, not a finding)

`.cargo/config.toml` points `target-dir` at a directory shared by all worktrees (`~/.cache/mssql-ui-target`). Without a forced rebuild, `cargo test` ran a stale binary that had no `ui::editor` tests: 47 tests listed instead of 50. The green run reported in round 1 was probably stale in the same way. Reviewers and the overseer should touch the sources, or use a per-worktree target dir, before trusting a test run.

VERDICT: accept

KANBAN-DONE M-10
