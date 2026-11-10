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


## Rework round 2: fix these review findings (your code is on this branch)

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
# P-16 review — test-coverage, round 1

Scope: `git diff build...HEAD` (ae45b6d). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (458 passed).
Probes below were run in a scratch copy, not in the worktree.

## Findings

1. `src/ui/editor.rs:176-197` (no test) — once open, the popup never closes on a non-word character, and no test types one. `was_open` keeps calling `complete`, and on an empty word that returns candidates again. Probes:
   - type `SELECT * FROM ord ` → popup still lists `orders`, `lines`; Enter → `"SELECT * FROM ord [orders]"`
   - type `SELECT * FROM orders WHERE note = 1` → Enter → `"SELECT * FROM orders WHERE note = 1order_id"`

   Why it matters: after any identifier on a line, Enter at the end of that line inserts a candidate instead of a newline. That breaks normal typing. The AC edge "typing filters live" / "Enter with the popup open does not insert a newline" needs a test for typing a space or operator after a word. That test fails today, so the code needs rework too.
2. `src/ui/editor.rs:314` `apply_candidate` — the AC asks for "the pure parts (applying a candidate to text + cursor) are tested". The only tests go through egui, and they use ASCII text with a forward range. Two bugs would pass every test:
   - using byte offsets instead of `byte_of_char` (wrong slice or panic after `é`/`€`)
   - a broken reversed-range branch

   Add direct unit tests: non-ASCII before the range, a reversed range, an empty range (pure insert), and the returned cursor index in each case.
3. `src/ui/editor.rs:996` `probe_range` — debug leftover: it prints with `println!` and asserts nothing. It catches no bug. Remove it.
4. `src/ui/editor.rs:265` — Up is never pressed in a test. Swapped Up/Down, or an ignored Up, passes everything. Probe Down, Down, Up + Enter → candidate 1, correct. Add the Up step to `arrow_keys_move_the_selection_and_tab_accepts`.
5. `src/ui/editor.rs:818` — `candidate.min.y > typed_line.min.y` also passes if the popup overlaps the typed line (for example, placed at the cursor's top + 1px). The column is never checked. Assert `candidate.min.y >= typed_line.max.y` so the test actually checks "below the cursor".
6. `src/ui/editor.rs:283` `count_plain_press` — its doc says Shift+Enter must stay a newline while the popup is open. No test covers it. Switching to `consume_key` would pass. The probe gives `"SELECT * FROM ord\n"`, which is correct. Add that as a test.
7. `src/ui/editor.rs:218-221` — no test covers Explain with a selection (it must send only the selection) or Explain on a blank buffer (it must send nothing). The Run tests cover the shared `request_sql`, but the Explain path builds its own call to it. Dropping `self.selection` there would pass. Minor.




