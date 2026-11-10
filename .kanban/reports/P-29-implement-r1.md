# P-29 — Settings: AI providers — implement r1

## Changed

| File | What |
|---|---|
| `src/ui/settings.rs` | filled in the stub: `SettingsAction`, `Settings` (`new`/`set_providers`/`show`), `split_command`, private `Form`/`untitled`/`command_line`/`quoted`/`commit`, 16 tests |

Only that file: `git show --stat HEAD` → `src/ui/settings.rs | 797 +++++, 1 -`. `Cargo.toml` untouched,
no new dependency, no `#[allow(..)]`, no `unwrap`/`expect` outside tests.

## Implementation notes

- Window: `egui::Window::new("Settings").collapsible(false).resizable([true,false]).open(open)`;
  `show` returns early while `*open` is false, `.open(open)` lets the title-bar ✕ close it.
- Left column: one row per provider — `selectable_label(name)`, weak `command_line`, weak `local` when
  `local`, `★` when `is_default`; `New` and `Delete` under it (`Delete` only enabled when the open form
  shows a saved provider). Clicking a row opens the form on that provider.
- Right column: `Name`, one `Command` line, `Local model`, `Default`; under the command field
  `Examples:` `claude -p` · `qwen` · `ollama run qwen3`, then the note
  "The prompt carries schema, SQL and, when you include them, result rows: run the command without tool
  or file permissions." `Save` / `Cancel`; `Delete` asks in the form (`Delete <name>? Yes/No`).
- `Save` → `commit`: name trimmed and non-blank, `split_command(&command)` → `Save(AiProvider)`;
  a validation error stays in the form (red label), no action.
- `Delete` → confirm → `Delete(id)`; `Yes` closes the form, `No` only clears the flag.
- `split_command`: whitespace split, `'…'`/`"…"` group, outside quotes `\` escapes the next char; inside
  `"` a `\` escapes only `"` and `\` and stays literal before anything else; inside `'` nothing escapes
  (a Windows path survives). Unclosed quote → `Err("Close the ' in the command.")`, trailing `\` → `Err`,
  no words → `Err("Enter a command, for example: claude -p")`.
- The form's command line is rebuilt with `quoted()`: a word holding whitespace or a quote comes back as
  `"…"` with `\"`/`\\`, so re-opening a saved provider and saving again keeps its arguments.
- A `New` provider starts `local: false` (locality is a claim, not a default) and `is_default` only when
  the list is empty, so the panel always has a preselected provider.

## Tests (bug named in the comment above each)

| Test | AC |
|---|---|
| `a_quoted_space_stays_one_argument` | split on whitespace, `'…'` and `"…"` honoured |
| `a_backslash_keeps_the_next_character_in_the_word` | backslash escapes; also `\"` inside `"` |
| `inside_quotes_a_backslash_stays_a_backslash` | no escaping inside `'`, literal `\` inside `"` |
| `an_unclosed_quote_is_an_error` | unclosed quote → `Err` |
| `a_command_of_only_spaces_is_an_error` | empty → `Err` |
| `the_list_shows_name_command_local_flag_and_default_star` | list: name, command, `local`, ★ (one star) |
| `the_form_shows_the_examples_and_the_warning` | examples + note under the command field |
| `save_splits_the_command_line_into_program_and_args` | Save → `Save`, name trimmed, form closes |
| `only_the_first_new_provider_starts_as_the_default` | first provider default, second not |
| `a_blank_name_is_not_saved` | blank name blocked |
| `a_command_that_does_not_split_is_not_saved` | unparseable command blocked, error shown |
| `an_argument_with_a_space_survives_the_form_round_trip` | `ollama run "qwen3 7b"` round-trips |
| `delete_asks_before_it_removes_the_provider` | Delete → confirm → `Delete(id)` |
| `no_in_the_confirmation_removes_nothing` | `No` clears the confirmation |
| `a_frame_without_a_press_asks_for_nothing` | no action leaking per frame |
| `a_closed_window_draws_nothing_and_asks_for_nothing` | `open=false` closes the window |

Mutation-checked (each mutation broke exactly the intended test(s), then reverted): quoting dropped,
window drawn while closed (`.open(open)` removed **and** guard removed — the guard is what pins it,
`.open(open)` is what makes the ✕ work), `local` not drawn, ★ not drawn, confirmation not drawn,
save without `split_command`, examples dropped, note dropped, name not trimmed, blank name accepted,
escape dropped, escaping applied inside `'`, `\` dropped in the `"` fallback, unclosed quote accepted,
empty command accepted, first-provider default dropped.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished … [unoptimized + debuginfo]` with no warnings under `-D warnings`;
`cargo test -q` → 395 passed, 0 failed, 3 ignored (lib) + 2 passed (examples) + 43 ignored (live-target).
`ui::settings` alone: 16 passed, 0 failed.

## Open

- Nothing calls `Settings::show` yet: wiring the `Settings` button and the store round-trip is P-31
  (`ui/app.rs`, out of bounds here).
- The window keeps no app-side error line (e.g. a store save failure): the fixed interface has no
  `set_error`, so P-31 has to surface that itself.
- No HTTP providers (out of scope per card).

## Commit

`08a6a8d P-29: Settings: AI providers` (branch-local, not pushed).

KANBAN-DONE P-29
