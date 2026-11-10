# Q-05 review — test-coverage (r3)

`cargo test -q`: 647 passed.

## r2 findings

A. Database text lost per frame — fixed: the text lives in `ProfileForm.database`, kept across frames, trimmed into `cfg.database` on Save. `what_is_typed_into_the_database_field_is_saved` types through events and checks both the drawn field and the saved value; the Redis index tests now type through the field too (`type_in`). No new defect.
B. Redis validation — host fixed (`a_redis_profile_needs_an_address`). Port 0 for Redis still has no test.

## Remaining (non-blocking)

- src/ui/profiles.rs:~575 (`validate_redis`) — the port-0 refusal is untested; deleting it would pass. Not reachable from the form (the `DragValue` clamps to 1..=65535), so only a stored profile with port 0 hits it. A one-line test would pin it.

VERDICT: accept

KANBAN-DONE Q-05
