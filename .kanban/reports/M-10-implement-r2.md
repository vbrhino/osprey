# M-10 — implement report (r2)

Branch `kanban/M-10`, commit `5c24595` "M-10: gate the run on Cmd/Ctrl+Enter, test the run request"
(on top of r1 `88a91a6`). Only `src/ui/editor.rs` touched (+41/−7; card total 147 lines, one file).

## Findings fixed

| Finding (seat) | Fix |
|---|---|
| architecture + code-guidelines + test-coverage: the `bool` from `consume_shortcut` was discarded, so `show` returned `Some(sql)` on every non-blank frame | `let pressed = ui.input_mut(|i| i.consume_shortcut(..));` and the result now goes through `run_request(pressed, ..)`, which returns `None` unless pressed. The consume still happens before `TextEdit::show`, so Enter never reaches the widget as a newline. |
| code-guidelines: `sql_to_run(..)` + `to_owned()` ran (and allocated a `String`) every frame | `pressed.then(|| sql_to_run(..).to_owned()).filter(|sql| !sql.is_empty())` — the slice and the allocation only happen on a press. |
| code-guidelines: `std::ops::Range` written out twice | `use std::ops::Range;` (same type, signature unchanged). |
| test-coverage: criterion 5 had no test at any level; the run decision lived inline in the exempt `show` | decision pulled into the private `run_request(pressed, text, selection) -> Option<String>` with three tests (see below). |
| test-coverage: no case with **both** ends past the end | added `sql_to_run("SELECT é", Some(20..30)) == ""` to `a_range_past_the_end_is_clamped`. |
| test-coverage: whitespace-only whole text untested | added `sql_to_run("   \n ", None) == ""` to `no_or_empty_selection_runs_the_whole_buffer`. |

Public surface is unchanged and still exactly the architecture signatures: `sql_to_run`,
`Editor { pub text, private selection }`, `new`, `show`, `impl Default`. `run_request` and
`byte_of_char` are private.

## Tests now in the file (8)

| Test | Bug it catches |
|---|---|
| `no_or_empty_selection_runs_the_whole_buffer` (+ blank-text assertion) | empty selection slices out nothing → runs "" |
| `a_selection_runs_its_own_trimmed_text` | selection ignored / whitespace kept |
| `selection_ends_count_characters_not_bytes` | char index used as byte offset after `é`/`€` |
| `a_reversed_range_is_the_same_selection` | reversed `primary..secondary` → empty slice or panic |
| `a_range_past_the_end_is_clamped` (+ `20..30`) | only `end` clamped → panic on a non-char boundary |
| `no_press_is_no_run_request` | **the r1 defect**: `Some(sql)` on every repaint |
| `a_press_on_blank_text_is_no_run_request` | whitespace-only buffer or whitespace-only selection → an empty run reaches the DB thread |
| `a_press_requests_the_trimmed_selection` | the run request ignores the selection or skips trimming |

Mutation check for the new seam: replacing `pressed.then(..)` with an unconditional
`Some(sql_to_run(..).to_owned())` makes `no_press_is_no_run_request` fail
(`left: Some("SELECT 1"), right: None`); the file was restored byte-identical afterwards (`diff` clean).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy `Finished dev profile` with no warnings, `49 passed; 0 failed; 1 ignored`
(the ignored test is M-08's `tests/live.rs`, needs a server). Working tree clean after `cargo fmt`.

## Left open

- `show` itself is still untested (needs a window): that the shortcut is `Modifiers::COMMAND`
  (Cmd on macOS, Ctrl elsewhere) and that the consumed Enter does not insert a newline are for the
  overseer's functional check. Everything around that decision — pressed, blank, selection — is now covered.
- Standards note: the board says "no tests of private helpers"; `run_request` is private and tested
  because all three review seats named it as the seam whose absence let the defect through. If the
  overseer prefers the inline form, the gate is one line in `show` and the three tests go with it.

KANBAN-DONE M-10
