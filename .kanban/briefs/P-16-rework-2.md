# P-16 — Editor: completion popup, Explain and F12 shortcuts

You implement card P-16 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-16-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Extend `src/ui/editor.rs` as in `.kanban/architecture.md`.

## Constraints
- Consume Tab/Enter/Up/Down/Esc from input before the `TextEdit` when the popup is open.
- Set the cursor with `TextEditState::cursor.set_char_range` and `state.store`.
- Popup: `egui::Area` at the cursor rect from the `TextEdit` output (`galley_pos` + cursor rect).

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/src/widgets/text_edit/` (state, output).

## Boundaries
`src/ui/editor.rs`; elsewhere only the compile fix (callers of `show`).

## Acceptance criteria
- [ ] `show` returns `Run` on Ctrl+Enter / Run button, `Explain { actual: false }` on Ctrl+L, `Explain { actual: true }` on Ctrl+Shift+L, `GoToDefinition` on F12 with the identifier at the cursor
- [ ] typing a word character or Ctrl+Space opens a popup of up to 12 candidates below the cursor; Up/Down select, Tab/Enter accept (replacing the returned range), Esc closes; typing filters live; Enter with the popup open does not insert a newline
- [ ] accepting moves the cursor to the end of the inserted text
- [ ] an `Explain` button next to `Run`
- [ ] the pure parts (applying a candidate to text + cursor) are tested

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.

## Rework (overseer, 2026-11-10): your code is on branch `kanban/P-16`

Three rounds did not converge. Fix only these code-guidelines findings; the rest are overruled (taste):

1. `src/ui/editor.rs` tests: delete the leftover debug test `probe_range` (`println!`, no assertion).
2. `src/ui/editor.rs` `show`: drop the `std::mem::take(&mut self.text)` / restore; pass `&mut self.text`
   to `TextEdit::multiline` directly, so an early return cannot leave the buffer empty.

Small targeted edits; never delete another test. Commit after each finding.


## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# P-16 review — code-guidelines, round 2

fmt, clippy `-D warnings`, tests: clean.

Round-1 findings:
- `probe_range` debug test — fixed (gone).
- `mem::take` of `self.text` — fixed (`TextEdit::multiline(&mut self.text)`, editor.rs:154).
- `candidates.get(selected).cloned()` — fixed (borrowed, editor.rs:171, :191).
- `request_sql(true, ..)` flag — fixed (`request` fn, no bool-literal flag).
- implicit early-return priority — fixed (`request` documents order: explain, run, definition).

New defect from the fix:
- src/ui/editor.rs:236 (`request`) — `sql_to_run(text, selection).to_owned()` runs every frame, even when no key/button fired; copies the whole editor buffer per frame (plus `self.selection.clone()` at the call site). Hot-path allocation the guideline forbids. Compute `sql` only inside the branches that need it (explain / run), or return early when nothing was triggered.




