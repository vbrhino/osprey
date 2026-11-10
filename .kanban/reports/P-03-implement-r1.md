# P-03 — implement report (r1)

Branch `kanban/P-03`, commit `0d7d6ec P-03: Profiles: AI local-only flag`.

## Changes

| File | Change |
|---|---|
| `src/store/profiles.rs` | `Profile` gains `pub ai_local_only: bool` (one-line `///`). `profiles()` SELECT adds `ai_local_only`; `save_profile` INSERT adds the column, its `?` and `ai_local_only = excluded.ai_local_only` in the ON CONFLICT SET list; `row_to_profile` reads column 11. Tests: helper `profile()` sets it false; `save_profile_inserts_a_new_row_and_updates_every_field_of_its_id` edits it false→true (catches a column missing from the SET list); `profiles_round_trips_every_field_of_a_profile` carries `ai_local_only: true` on one profile and `false` on the other (catches a dropped/swapped column in INSERT or SELECT). |
| `src/ui/profiles.rs` | Form adds `ui.checkbox(&mut form.profile.ai_local_only, "AI: local providers only")` as the last grid row; `new_profile()` starts it off. New test `the_form_toggles_the_local_only_flag_into_the_saved_profile`: Edit an existing profile, click the checkbox label, assert the form field flipped and the `Save` action carries `ai_local_only: true`. `new_starts_read_only_on_the_local_port` now pins `ai_local_only: false` in the expected new profile (its comment names the extra bug). |
| `src/ui/app.rs` | compile fix only: `ai_local_only: false` in the test `profile()` literal. |

No `Cargo.toml`, no new dependency, no `#[allow(..)]`, no `unwrap()`/`expect()` outside tests. Schema v2 (`profiles.ai_local_only INTEGER NOT NULL DEFAULT 0`) already landed in P-02; the v1→v2 migration test in `store/db.rs` already proves an existing profile loads with the flag off.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no-op, clippy `Finished` with no warnings, `cargo test -q` 253 passed / 0 failed / 3 ignored (lib), 22 ignored (live tests), 2 passed (integration). Nothing connected to port 1433.

Mutation-checked both new assertions before committing:
- dropping `ai_local_only = excluded.ai_local_only` from the SET list → `save_profile_inserts_a_new_row_and_updates_every_field_of_its_id` fails.
- removing the checkbox from the form → `the_form_toggles_the_local_only_flag_into_the_saved_profile` fails.
Both reverted; tree re-verified green.

## Acceptance criteria

- [x] `ai_local_only` round-trips through `save_profile` / `profiles()`
- [x] the form shows and edits it; a new profile starts with it off

## Open

- Nothing enforced yet: the flag is stored and edited only. Enforcing it against `ai_providers.local` is P-31, out of scope here.
- The profile list row does not show the flag (only `RO` today); not in scope, mention if the reviewers want a marker there.

KANBAN-DONE P-03
