# Q-05 — implement report (r3)

Round 3 answers the test-coverage r2 review (verdict **rework**: findings A and B). Architecture and
code-guidelines had already accepted r2.

## Changed files

- `src/ui/profiles.rs` — only file touched.
  - **A (the defect r2 introduced):** the database text is a field of the form again —
    `ProfileForm { profile, password, database, error }`, seeded from `profile.cfg.database` in
    `new`, edited in place by the `TextEdit`, and written into `profile.cfg.database` (trimmed,
    empty → `None`) only on Save. r2 rebuilt a per-frame local from the profile, so typed text was
    thrown away before Save.
  - tests now type into the field through events instead of writing the model behind the form:
    `type_in` clicks the empty field by its hint (`the login's default` / `0`) and sends
    `Event::Text` per character. `typed_database` (which set `profile.cfg.database` directly and
    masked the defect) is gone; the Redis index cases go through the typed path.
  - new `what_is_typed_into_the_database_field_is_saved`: types `sales`, asserts the field still
    draws it a frame later and that Save carries `Some("sales")` — this is the test that fails on
    the r2 code.
  - **B:** new `a_redis_profile_needs_an_address` covers the Redis blank-host refusal with its
    message.
  - test count: 28 in `ui::profiles`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; `647 passed; 0 failed; 5 ignored` (lib), integration suites ok (the 43
live-target tests stay ignored as before).

Committed on `kanban/Q-05`: `2b32440 Q-05: keep the typed database text in the form, type it in the
tests`. Not pushed.

## Left open

- **B, port 0:** not reachable through the form, so it has no form test. The Port field is a
  `DragValue` with `range(1..=65535)`, which clamps a stored 0 to 1 while drawing — a profile saved
  with port 0 is repaired on the first look at the form rather than refused. The port guard stays in
  `validate_redis` (it mirrors `connect::validate` for the Q-23 path); the refusal itself is tested
  where it is reachable, in `connect::validate`'s `port_zero_is_rejected`. If the reviewer wants a
  Redis form test for it, the port field has to stop clamping — say the word and I will drop the
  range and validate instead.
- Unchanged from r2: `connect::validate(cfg)` keeps its pinned signature and the Redis rules live in
  `profiles.rs::validate_redis` (which repeats the host message); the form is an `egui::Modal`
  because egui 0.37 has no `Window::modal`; the AI checkbox is still shown for Redis profiles.

KANBAN-DONE Q-05
