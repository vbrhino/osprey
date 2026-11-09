# M-11 — implement r2 (rework of architecture + test-coverage)

## Changed

- `src/ui/connect.rs` only (+33 / −13). Commit `a4b378b M-11: keep the database box in cfg.database, test its mapping` on `kanban/M-11`, not pushed.

## Findings addressed

| Review | Finding | What I did |
|---|---|---|
| architecture (rework) | private `database: String` not in the fixed shape; text lives in two places, a prefilled `cfg.database` is ignored and silently lost | field dropped. `ConnectForm` is now exactly `{ pub cfg, pub error }`. `show` seeds a frame-local `database` buffer from `cfg.database`, and writes it back every frame, so `cfg.database` is the single source of truth and a prefilled form opens with that text |
| architecture / code-guidelines / test-coverage | `egui::__run_test_ui` is a hidden doc-test helper | replaced with the public `egui::Context::default().run_ui(egui::RawInput::default(), ..)` + `output.drop_without_applying_deltas()` |
| test-coverage (rework) | AC "empty database field gives `database: None`" had no test | extracted `fn database_from(text: &str) -> Option<String>` and tested it: `""`/`"   "` → `None`, `" Wide World Importers "` → `Some("Wide World Importers")` |
| code-guidelines | `let mut port = self.cfg.port; … self.cfg.port = port;` round-trip | removed; `egui::DragValue::new(&mut self.cfg.port)` borrows the field directly |
| code-guidelines | `self.database.trim()` computed twice | now trimmed once, inside `database_from` |
| code-guidelines | `show` doc read as if the reason were returned | "on a Connect press `Some(cfg)` when `validate` passes, otherwise `None` with the reason in red" |

## Write-back rule (the one judgement call)

Every frame `cfg.database = Some(<text as typed>)`; only on a press does `database_from` map a blank
box to `None` and trim the kept name. Trimming on every frame would re-seed the box trimmed and eat
the spaces a name like `Wide World Importers` needs while typing. Mid-edit `cfg.database` can
therefore be `Some("")`; the value `show` returns is always the mapped one, and the field doc says
`cfg` is "complete and valid only in the value `show` returns".

## Tests (9 in this file, 2 new)

`a_blank_host_is_rejected`, `port_zero_is_rejected`, `a_blank_user_is_rejected`,
`an_empty_password_is_accepted`, `a_blank_database_field_asks_for_the_login_default` (new),
`a_database_name_keeps_its_inner_spacing` (new), `new_starts_from_the_local_defaults`,
`default_builds_the_same_form_as_new`, `no_press_submits_nothing`.

Deviation from the brief: the brief says "no tests of private helpers", the test-coverage review
demanded a test for AC5, which has no public path — the extracted mapping is the only way to cover it.
Mutation-checked: dropping the `trim` in `database_from` fails
`a_database_name_keeps_its_inner_spacing` (`left: Some(" Wide World Importers ")`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile`, no warnings; `cargo test -q` →
`63 passed; 0 failed; 1 ignored` (64 in `src`, 9 of them in `ui::connect`; the 1 ignored is the
pre-existing live-server test).

## Open

- AC4 (button returns `Some` only when valid, error in red) and the visual layout stay
  overseer-checked; `show` is exempt from tests and a headless click is not simulated.
- `#[derive(Clone, Debug, PartialEq)]` on `ConnectForm` kept (needed by the `Default` test);
  `Default` is a hand-written impl delegating to `new`. Drop the derives if a reviewer wants the
  struct bare.

KANBAN-DONE M-11
