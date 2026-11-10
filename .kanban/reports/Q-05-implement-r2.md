# Q-05 — implement report (r2)

Round 2 works through the r1 reviews: architecture (accept, 5 findings), code-guidelines (accept,
2 taste findings), test-coverage (**rework**, 5 findings).

## Changed files

- `src/ui/connect.rs` — **reverted to the pinned interface**: `pub fn validate(cfg: &ConnConfig)`
  exactly as `architecture.md:442` lists it, and its original tests. (arch 1)
- `src/ui/profiles.rs`
  - `validate(profile)` now holds the kind-specific rules: SQL Server goes through
    `connect::validate`, Redis through the private `validate_redis` (host, port, database empty or
    0–15, user optional — the default ACL user has no name). (arch 1, test 2)
  - `default_port` / `switched_port` are private again; the port behaviour is tested through the
    form. (arch 2)
  - the database field is a `String` edit buffer in `draw`, written back trimmed on Save only: no
    `Option` round-trip per frame, and a space typed as the first character survives. (arch 4, cg 2)
  - `FORM` doc no longer claims "one per manager" — `Id::unique` is a constant hash, one for the app. (arch 3)
  - tests: `the_kind_selector_moves_a_default_port_and_keeps_a_typed_one` (new profile: 1433→6379,
    back to 1433, and a port set to 14330 survives the switch — all driven through the Kind
    selector, no helper test); `a_saved_profile_switches_its_default_port_with_its_kind` pins the
    reading for a saved profile; `cancel_and_escape_close_the_form_without_saving` (Cancel button and
    Escape both close the form and ask for nothing); `a_redis_database_is_an_index_the_server_has`
    (refuses 16 / -1 / "cache" with the message, saves "15", " 7 " → `7`, "  " → no index);
    `a_redis_profile_saves_without_a_user`; `the_colour_picker_writes_its_colour_into_the_profile`
    (clicks the swatch, drags the R channel in the picker popup, `profile.color` goes from `None` to
    `Some(..)`). Dropped `switching_kind_moves_a_default_port_and_keeps_a_typed_one` (a test of a
    now-private helper).
  - test helpers added: `pick_kind`, `center_from`, `swatch`, `drag` (a DragValue drag over several
    frames), `typed_database`, `escape`.
- `src/ui/app/tests/connection.rs` — `bar_text` gets its light-text case back with a dark fill, so
  the WHITE branch is not dead. (test 3) Still the only file outside the card's boundary; no
  production code outside `src/ui/profiles.rs` changed.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; `645 passed; 0 failed; 5 ignored` (lib), integration suites ok (the 43
live-target tests stay ignored as before).

Committed on `kanban/Q-05`: `4acb401 Q-05: keep connect::validate pinned, cover cancel, picker and
index padding`. Not pushed.

## Left open

- `validate_redis` repeats the host and port messages of `connect::validate`. That is the price of
  keeping the pinned signature and the card boundary; if the overseer would rather amend
  `architecture.md:442` to `validate(kind, cfg)`, the kind-aware version from r1 (commit `f5285ea`)
  folds both back into one path.
- Redis user-optional is now a rule of the profile form, not of `connect::validate`. Q-23's connect
  path must not re-impose a user for Redis.
- `egui::Modal` instead of the doc's "modal `egui::Window`" (egui 0.37 has no `Window::modal`);
  unchanged from r1, still for the overseer to bless or amend in the doc.
- The database index is stored as trimmed text in `cfg.database`; `KvConfig::from_conn` (Q-23) parses it.
- AI checkbox still shown for Redis profiles; out of the acceptance criteria, belongs to the card
  that turns AI off for Redis tabs.

KANBAN-DONE Q-05
