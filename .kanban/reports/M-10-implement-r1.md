# M-10 — implement report (r1)

Branch `kanban/M-10`, commit `88a91a6` "M-10: SQL editor with run-selection shortcut".

## Changed files

| File | Change |
|---|---|
| `src/ui/editor.rs` | +113 lines, only file touched |

## What is in it

- `pub fn sql_to_run(text: &str, selection: Option<std::ops::Range<usize>>) -> &str`
  - `None` or `start == end` → `text.trim()`.
  - reversed range swapped; char indices → byte offsets via `char_indices().nth(i)`,
    `map_or(text.len(), |(byte, _)| byte)` so index ≥ char count clamps to end of text; slice then `trim()`.
  - private helper `byte_of_char(text, index) -> usize`.
- `pub struct Editor { pub text: String, selection: Option<std::ops::Range<usize>> }`
  - `new()` (empty buffer, `selection: None`) + `impl Default` delegating to `new`.
  - `show(&mut self, ui) -> Option<String>`: first
    `ui.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter)))`
    (removes the Enter event, so `TextEdit` cannot insert a newline), then
    `TextEdit::multiline(&mut self.text).code_editor().desired_width(f32::INFINITY).desired_rows(12).show(ui)`;
    `self.selection` is refreshed every frame from `output.cursor_range` as
    `primary.index.0..secondary.index.0` (egui 0.37 `CharIndex` newtype → `usize`);
    returns `Some(sql.to_owned())` only when `sql_to_run` is non-empty, so whitespace-only SQL → `None`.
- No public item beyond the architecture signatures; no `Cargo.toml`, `lib.rs` or other-module change.

## Tests (`#[cfg(test)] mod tests`, bottom of file)

| Test | Bug it catches |
|---|---|
| `no_or_empty_selection_runs_the_whole_buffer` | empty/absent selection slices out nothing → runs "" |
| `a_selection_runs_its_own_trimmed_text` | selection ignored, or surrounding whitespace kept |
| `selection_ends_count_characters_not_bytes` | char index used as byte offset after `é`/`€` → wrong slice / panic |
| `a_reversed_range_is_the_same_selection` | `primary..secondary` reversed → empty slice or panic |
| `a_range_past_the_end_is_clamped` | no clamp → panic on non-char boundary / overshoot; also index == char count |

`show` is exempt (UI drawing code); its pure helper `sql_to_run` is fully covered.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Result: green, exit 0. clippy `Finished dev profile` with no warnings; `46 passed; 0 failed; 1 ignored`
(the ignored test is M-08's `tests/live.rs`, needs a server). Working tree clean after `cargo fmt`.

Two fixes were needed to get there (both in tests, no `#[allow]`):
- clippy `reversed_empty_ranges` rejects the literal `17..9`; the reversed range is now built from two
  locals, which is also how it arrives from egui.
- the multi-byte test's expected range was off by one (`16..20` → `16..21`).

## Left open

- Nothing in scope. Runtime behaviour of `show` (Cmd/Ctrl+Enter returns `Some(sql)`, no newline inserted)
  is not unit-tested — it needs a window; the card says the overseer checks it.
- `Editor` has no `Debug` derive (not in the architecture signature); say the word if M-13 wants one.

KANBAN-DONE M-10
