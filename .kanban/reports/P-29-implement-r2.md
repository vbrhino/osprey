# P-29 — Settings: AI providers — implement r2 (rework after the review round)

## Changed

| File | What |
|---|---|
| `src/ui/settings.rs` | +116 / −29: two small code changes (command-field hint, no vec shift) and the test module reworked — 16 → 19 tests |

Only that file (`git diff --stat` → `src/ui/settings.rs | 116 +++++, 29 -`). No `Cargo.toml`, no
`#[allow(..)]`, no `unwrap`/`expect` outside tests.

## Test-coverage findings — what each became

| # | Finding | Fix |
|---|---|---|
| 1 | `EXAMPLES[0]` doubled as the Command field's `hint_text`, so the "claude -p" example assertion was vacuous | hint is now `"the program, then its arguments"`; the test names the three example strings literally instead of iterating `EXAMPLES`, and checks the note by its facts (`schema`, `SQL`, `result rows`, `without tool or file permissions`) instead of the `NOTE` constant |
| 2 | no test for the trailing-backslash `Err` | `an_unclosed_quote_or_escape_is_an_error` now also asserts `split_command("claude -p \\")` → `Err("A command may not end in a backslash.")` |
| 3 | no test for the truly empty string | `an_empty_command_is_an_error` asserts both `""` and `"   "` |
| 4 | `started` semantics untested (empty quoted argument, quote glued to a word) | new `an_empty_quoted_argument_and_a_quote_glued_to_a_word_stay_arguments`: `claude -p ""` → `["-p", ""]`, `claude 'a'"b c"d` → one word `ab cd` |
| 5 | round-trip only covered a space; `quoted`'s `"`/`'`/`\` branches untested | `an_argument_with_spaces_or_quotes_survives_the_form_round_trip` round-trips `qwen3 7b`, `say "hi"`, `C:\x`, `it's` through the form's command line and back through Save |
| 6 | Cancel untested; Delete enabled for an unsaved provider untested | new `cancel_closes_the_form_without_saving_anything` (form closed, no action, list untouched) and `delete_stays_off_for_a_provider_that_was_never_saved` (New form: Delete does nothing, no confirmation) |
| 7 | `a_frame_without_a_press_asks_for_nothing` low value | dropped; the `None` asserts in the delete/cancel/checkbox tests cover the same bug |
| 8 | checkboxes never clicked, only field assignment | new `the_checkboxes_travel_into_the_saved_provider`: presses `Local model` and `Default`, then Save carries both |

## Code changes behind those findings

- Command field hint no longer repeats an example (finding 1).
- `split_command` end: `words.into_iter().next()` instead of `words.remove(0)` (code-guidelines taste:
  no vec shift). Behaviour unchanged.
- Left as is: `command_line` building a `String` per provider per frame — the reviewer called it fine for
  a short list, and caching it would add state the card does not need.

## Mutation checks (each mutation broke exactly the intended test, then reverted)

examples row dropped · `claude -p` removed from `EXAMPLES` · note wording weakened (`result rows` gone) ·
trailing backslash swallowed · empty command accepted · `started = true` on quotes replaced by a
non-empty-word check · `quoted()` stops escaping · Cancel saves instead of closing · Delete always
enabled · `Local model` checkbox bound to a copy · plus the r1 set (quoting, `.open(open)`/guard, `local`,
★, confirmation, save without split, name trimming, blank name, escapes inside `'`, `"` fallback,
unclosed quote, first-provider default).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished … [unoptimized + debuginfo]`, no warnings under `-D warnings`;
`cargo test -q` → 398 passed, 0 failed, 3 ignored (lib) + 2 passed (examples) + 43 ignored (live-target).
`ui::settings` alone: 19 passed, 0 failed.

## Open

- Nothing calls `Settings::show` yet — the `Settings` button and the store round-trip are P-31
  (`ui/app.rs`, out of bounds here).
- No app-side error line for a store save/delete failure: the fixed interface has no `set_error`, so P-31
  surfaces that itself.
- The architecture reviewer's failing `ai::runner::tests::every_event_wakes_the_ui` is not in this
  worktree: `src/ai/runner.rs` is still the P-27 stub (one doc line), and that test name appears nowhere
  here. Nothing in this card's diff touches it.

## Commits

- `08a6a8d P-29: Settings: AI providers` (r1)
- `d8dfaf7 P-29: rework round 1: test the split edges, the checkboxes, Cancel and the unsaved Delete` (r2)

Branch-local, not pushed.

KANBAN-DONE P-29
