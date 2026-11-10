# P-09 — implement report (r1)

Branch `kanban/P-09`, commit `e506c1a` — `P-09: run gate: override and confirm-before-write decisions`.

## Changed

- `src/ui/run_gate.rs` (+393, the only file touched)
  - `Gate { Run { allow_write }, Confirm { kind, reason } }`, `ConfirmKind { Override, Write }` — exactly the
    signatures in `.kanban/architecture.md`; no public items beyond them.
  - `decide(sql, read_only, override_on, confirm_writes)` — pure: read-only wins over `confirm_writes`;
    override always asks (the run also skips the backstop transaction); on a writable database the gate
    itself is the classifier, so only a script `check_read_only` refuses asks.
  - `ConfirmDialog::new/show/sql/kind` — `egui::Modal` (centred, backdrop blocks input). Title from the kind
    (`Run with writes allowed?` / `This script writes`), then `Database: <db>`, the reason, a separator, the
    first 10 lines of the SQL in monospace (`…` for the rest), then Confirm / Cancel.
    `Some(true)` Confirm, `Some(false)` Cancel, Esc or a click on the backdrop (`ModalResponse::should_close`),
    `None` while open.
  - Reason text is `Refused.0` (`INSERT is not allowed`), not `Refused`'s `Display`, which prefixes
    `read-only connection:` — wrong on a database that is not read-only. `no write detected` when the gate passes.

## Tests (11, all in the file)

- 7 for the `decide` table: read-only/override-off → `Run`; `confirm_writes` ignored on a read-only
  connection; override asks with the gate's reason; override on a read-only script says `no write detected`;
  confirm-writes asks for a refused script with the bare reason; confirm-writes leaves an allowed script alone;
  setting off → `Run`.
- 4 for the dialog, driven headless through `egui::Context::run_pass` (no other UI test in this repo does
  this; it is the only way to reach `show`): stays open until answered, Esc → `Some(false)`, a pointer click
  on the drawn `Confirm` label → `Some(true)`, and the drawn text carries the title, `Database: Sales`, the
  reason and exactly the first 10 lines of a 12-line script.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings, `264 passed; 0 failed; 3 ignored` (lib), examples `2 passed`, `tests/live.rs`
22 ignored (never run — no connection to port 1433).

## Open

- Nothing wired: `decide` and `ConfirmDialog` have no callers yet — that is P-10.
- `ConfirmDialog` uses one fixed modal id (`run_gate_confirm`); P-10 must keep one dialog open at a time.
- A click on the backdrop cancels (egui `Modal` default). Safe default for a write; say so if the review
  wants the backdrop inert.

KANBAN-DONE P-09
