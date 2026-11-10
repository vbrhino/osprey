# P-03 review — test-coverage (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` — green (253 passed).

## Coverage per criterion

- `ai_local_only` round-trips through `save_profile` / `profiles()`
  - `src/store/profiles.rs` `profiles_round_trips_every_field_of_a_profile`: one row `true`, one `false` → catches the column missing from INSERT or SELECT, and a wrong `row.get(11)` index (reads a neighbouring bool that differs in at least one row).
  - `save_profile_inserts_a_new_row_and_updates_every_field_of_its_id`: update `false → true` → catches `ai_local_only` missing from the `ON CONFLICT ... SET` list.
  - Legacy rows default to off: covered by the P-02 migration test (`src/store/db.rs:346`); `insert_raw` rows load without error through the new SELECT.
- The form shows and edits it
  - `src/ui/profiles.rs` `the_form_toggles_the_local_only_flag_into_the_saved_profile`: finds the checkbox by label, clicks it, asserts no save on click, flag set in the form, and the full `Save` action carries `ai_local_only: true` with every other field unchanged → catches a missing checkbox, a checkbox bound to a copy, and a save that drops the field.
- A new profile starts with it off
  - `new_starts_read_only_on_the_local_port` compares the whole new `Profile`, now including `ai_local_only: false` → catches `new_profile()` defaulting it on.

## Findings

None. (Untick `true → false` in the form is not tested; the egui checkbox binding is symmetric, so no plausible bug is left uncaught. `Form::new` takes the stored profile as-is, so a load that resets the flag is not a realistic path.)

VERDICT: accept
KANBAN-DONE P-03
