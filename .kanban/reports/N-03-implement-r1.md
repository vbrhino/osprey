# N-03 implement report (r1)

Branch `kanban/N-03`, commit `31a39dc N-03: ConnConfig read_only, redacted Debug, DbKey` (not pushed).

## Changes

| File | Change |
| --- | --- |
| `src/conn/config.rs` | `pub read_only: bool` added last in `ConnConfig`; `Debug` removed from the derive and hand-written (`f.debug_struct("ConnConfig")`, fields in declaration order, `password` as `&if self.password.is_empty() { "" } else { "***" }`); `pub struct DbKey { server_name, database }` with exactly `#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]`, no methods; 2 new tests in the existing `mod tests`. |
| `src/ui/connect.rs` | compile fix only: `read_only: false` in the two exhaustive `ConnConfig { .. }` literals (`ConnectForm::new`, test `new_starts_from_the_local_defaults`). |

`src/db/worker.rs` and `tests/live.rs` literals use `..ConnConfig::default()`, so they needed no change.
`to_tiberius` and `display_name` untouched.

## Tests added

- `debug_lists_every_field_in_declaration_order_with_the_password_redacted` — exact `Debug` string; catches a leaked password, a dropped field (e.g. `read_only`) and a wrong field order in one assertion.
- `debug_prints_an_empty_password_as_empty` — catches the empty password being redacted to `"***"`, which would hide that no password was given.

No test for `DbKey`: it has no behaviour, a derive test would be coverage-only.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile` with no warnings; unit tests 90 passed / 0 failed / 2 ignored; `tests/live.rs` 6 ignored (not run, no connection to 1433); examples 2 passed.

## Open

- `read_only` is not read anywhere yet — N-08 (the gate) uses it.
- `DbKey` is not constructed anywhere yet; `store`/`session` cards (N-05/N-07) do.
- `db/protocol.rs` still keeps `Command` non-`Debug` ("a derived `Debug` would print the password of `ConnConfig`"). That reason is now gone — `ConnConfig`'s `Debug` redacts — so `Command` could derive `Debug`. Out of scope for N-03 (boundaries: `config.rs` plus the compile fix); flagging it for the reviewer.

KANBAN-DONE N-03
