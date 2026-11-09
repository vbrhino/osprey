# M-11 — implement r1

## Changed

- `src/ui/connect.rs` (only file touched, +221): implemented `validate`, `ConnectForm`
  (`cfg`, `error`, private `database: String`), `new`, `show`, `impl Default`, and
  `#[cfg(test)] mod tests`.

## How it meets the criteria

- `validate` — three separate checks, each its own message: blank/whitespace host
  ("Enter a host name or address."), `port == 0` ("Enter a port between 1 and 65535."),
  blank user ("Enter a user name."). Empty password is not checked → accepted.
- `new()` — host `localhost`, port 1433, database `None`, user `sa`, empty password,
  `trust_cert` and `encrypt` true.
- `show` — `egui::Grid::new("connect").num_columns(2)`, `DragValue::new(&mut port).range(1..=65535)`,
  `TextEdit::singleline(..).password(true)` for the password, two checkboxes, `Connect` button.
  On press: `cfg.database` = trimmed field or `None` when blank, then `error = validate(&cfg).err()`.
  The error is drawn every frame it is set with `ui.colored_label(ui.visuals().error_fg_color, ..)`;
  `show` returns `Some(cfg.clone())` only on a press with no error.
- Empty database field → `database: None` (trimmed otherwise).

## Tests (6, all in this file)

`a_blank_host_is_rejected`, `port_zero_is_rejected`, `a_blank_user_is_rejected`,
`an_empty_password_is_accepted`, `new_starts_from_the_local_defaults`,
`default_builds_the_same_form_as_new`, plus `no_press_submits_nothing` which drives `show`
one headless frame through `egui::__run_test_ui` and asserts it hands out no config and no error.
No test of a private helper; the database→`Option` conversion and the click path are not unit-tested
(`show` is exempt per brief).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile` with no warnings; `cargo test -q` →
`61 passed; 0 failed; 1 ignored` (55 before this card + 6 new).

## Notes / open points

- Added `#[derive(Clone, Debug, PartialEq)]` on `ConnectForm` (needed to compare forms in the
  `Default` test). `Default` is a hand-written impl delegating to `new`, not derived.
  Drop the derives if the architecture review wants the struct bare.
- Committed on `kanban/M-11`: `2345d29 M-11: connection form with host/port/user validation`. Not pushed.
- Criteria 4 (button returns `Some` only when valid, error in red) and 5 (empty database → `None`)
  are code-level only; they need the overseer's visual check in the running app (M-13 wires the form).

KANBAN-DONE M-11
