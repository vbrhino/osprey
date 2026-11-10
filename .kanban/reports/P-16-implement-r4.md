# P-16 — implement report (round 4, rework)

## Changed files

none. `git status` clean at `140cf70`; no commit made — there was nothing to change.

## Findings: both already landed in round 2 (`94fe01f`), still absent at HEAD

| finding | check on `src/ui/editor.rs` @ HEAD |
| --- | --- |
| 1. debug test `probe_range` | `grep -c probe_range` → 0; `grep -c 'println!'` → 0 (whole `src/`) |
| 2. `std::mem::take(&mut self.text)` / restore in `show` | `grep -c 'mem::take'` → 0; line 154 is `egui::TextEdit::multiline(&mut self.text)`; `show` has no early `return` — it ends in `request(...)` |

`git log -S` for both strings names only `ae45b6d` (added) and `94fe01f` (removed); the diff of
`94fe01f` carries the two `-` lines. `94fe01f` is an ancestor of HEAD, so the review that produced
this rework list read `ae45b6d`, not the branch tip.

The other round-1 code-guidelines findings are absent too: no `.cloned()` on candidates (line 181
borrows, line 191 passes `&candidate.insert`), no `request_sql` flag argument (one `request` helper,
line 229, priority order inside it).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, run against this worktree's sources:

- `cargo fmt --check` clean
- `cargo clippy --all-targets -- -D warnings`: `Finished dev profile in 2.01s`, no warning, no `#[allow]`
- `cargo test -q`: lib `466 passed; 0 failed; 4 ignored` (470 tests), examples `2 passed`,
  `tests/live.rs` `43 ignored` (live-target tests). `ui::editor`: 35 tests, all pass.

### Why the run needed an isolated target dir — likely the cause of the non-convergence

`.cargo/config.toml` (committed) sets `target-dir = "/Users/rhino/.cache/mssql-ui-target"`, shared by
every worktree under `~/Work/.worktrees/mssql-ui/`. Cargo hashes the unit from package name +
features, not the worktree path, so all card worktrees write the *same* `mssql_ui-<hash>` artifacts,
and the dep-info of the last builder lists only its own files — a changed file in another worktree
never marks the artifact stale.

First run in this worktree: `Finished in 1.40s`, 463 tests, and `cargo test --lib -- --list` had no
`popup` / `ctrl_l` / `f12` test at all — a binary built by a sibling worktree at 16:03, not this
branch's code. Reproduced, then fixed for this card:

```
cp -c -R /Users/rhino/.cache/mssql-ui-target /Users/rhino/.cache/mssql-ui-target-P16   # APFS clone, ~1 GiB
CARGO_TARGET_DIR=/Users/rhino/.cache/mssql-ui-target-P16 cargo clean -p mssql-ui
CARGO_TARGET_DIR=/Users/rhino/.cache/mssql-ui-target-P16 cargo fmt && … clippy … && cargo test -q
```

After that the lib lists 470 tests including all 35 `ui::editor` tests — the same totals as the
overseer's `P-16-verify.log`. Any verify run in a card worktree without `cargo clean -p mssql-ui`
(or an isolated target dir) can report another card's tests; a reviewer reading a stale test list can
also re-raise findings the branch already fixed.

## Left open

- Candidates are not clickable — the acceptance criteria name keys only; clicking outside the editor
  closes the popup because the editor loses focus.
- Esc closes the popup, but egui surrenders keyboard focus for an unmodified Escape before the editor
  sees the frame, so the user clicks the editor to type again.
- The app still passes an empty catalog and only carries out `Run`; the catalog cache and the Explain
  / GoToDefinition handling belong to P-18 / P-21.
- For the overseer, not for this card: the shared `target-dir` in `.cargo/config.toml`.

KANBAN-DONE P-16
