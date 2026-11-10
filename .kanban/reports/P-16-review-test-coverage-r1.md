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

VERDICT: rework

KANBAN-DONE P-16
