# Q-05 review — test-coverage (r2)

`cargo test -q`: 645 passed.

## r1 findings

1. Cancel/Escape — fixed (`cancel_and_escape_close_the_form_without_saving`).
2. Padded index — fixed in behaviour and test (`" 7 "` → `Some("7")`, `"  "` → `None`) — but see new finding A.
3. `bar_text` white branch — fixed (dark fill case added).
4. Kind switch via UI both ways, typed port kept, saved profile — fixed (`the_kind_selector_moves_a_default_port…`, `a_saved_profile_switches…`).
5. Colour picker wiring — fixed (`the_colour_picker_writes_its_colour_into_the_profile`).

## New defect introduced by the fix

A. src/ui/profiles.rs:123,194,256 — the fix moved the database text into a per-frame local (`let mut database = self.profile.cfg.database.clone()…`) that is only written back on Save. egui re-creates it from `profile.cfg.database` every frame, so what the user types is dropped on the next frame; the field cannot be edited in the real form and Save then stores `None`. The tests mask it: `typed_database` (profiles.rs:726) sets `profile.cfg.database` directly and never types into the field. Needs a test that types into the Database field through events (text event after focusing it, then Save) and asserts the saved value; the code must keep the text across frames.

B. src/ui/profiles.rs:569 (`validate_redis`) — host-empty and port-0 checks were copied from `connect::validate`, and the Redis versions of `port_zero_is_rejected` / blank host were dropped from connect.rs; no Redis test covers either refusal now. Add a Redis case for a blank host and port 0 in profiles.rs.

VERDICT: rework

KANBAN-DONE Q-05
