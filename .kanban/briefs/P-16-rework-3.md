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


## Rework round 3: fix these review findings (your code is on this branch)

### code-guidelines
# P-16 review — code-guidelines, round 1

fmt, clippy `-D warnings` and tests: clean.

Findings:
- src/ui/editor.rs (end of `mod tests`, `probe_range`) — leftover debug test: `println!` only, no assertion, tests nothing — dead code; delete it.
- src/ui/editor.rs `show`, `let mut text = std::mem::take(&mut self.text)` block — needless take/restore; `TextEdit::multiline(&mut self.text)` worked before and `output` does not borrow the buffer — a failing early path would also leave `self.text` empty; use `&mut self.text` directly.
- src/ui/editor.rs `show`, `candidates.get(selected).cloned()` — clones a `Candidate` (three `String`s) only to read `insert`; `candidates` is a separate Vec, so borrow (`.get(selected)`) and call `apply_candidate(&mut self.text, range, &candidate.insert)`.
- src/ui/editor.rs `show`, `request_sql(true, ..)` — bool literal as a flag argument; the explain branch could call `sql_to_run` + non-empty filter directly, or `request_sql` take the trigger as `Option`. Taste.
- src/ui/editor.rs `show`, early `return` on explain and F12 — a Run and an Explain (or F12) in the same frame drops the later one; harmless in practice, but `match`/priority order is implicit. Taste.





### test-coverage
# P-16 review — test-coverage, round 2

Scope: `git diff build...HEAD` (ae45b6d + 94fe01f). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (465 passed).
Probes and the mutant below were run in a scratch copy, not in the worktree.

All seven round-1 findings are addressed:
- The fix for the popup staying open is guarded by `typing_a_space_closes_the_popup` and `a_character_that_ends_the_word_closes_the_popup`.
- `apply_candidate` has direct unit tests.
- `probe_range` is gone.
- The Up key, the stronger position test, Shift+Enter, and Explain with a selection or on blank text are now tested.

## Findings

1. `src/ui/editor.rs:169` (`held = … && !typed_something`) — no test kills the mutant that drops `&& !typed_something`. With that mutant all 35 editor tests pass, and the round-1 bug comes back through Ctrl+Space:
   - Ctrl+Space on `SELECT * FROM `, then type a space, then Enter → `"SELECT * FROM  [orders]"`.
   - The real code gives `"SELECT * FROM  \n"`, which is correct.

   Why it matters: the new `held` state is exactly what keeps an empty-word popup up. The tests only cover "Ctrl+Space keeps it up" (`ctrl_space_opens_the_popup_on_an_empty_word`) and never "typing ends the hold". The two existing close-on-typing tests open the popup by typing, so `held` is false there.

   Add a test: Ctrl+Space on an empty word, type a space, assert the popup is gone and that Enter writes `\n`.




