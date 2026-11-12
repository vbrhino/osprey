# F-26 implement r1

## Changed
- `src/ui/app/run_on.rs` (new): `Run on…` picker (tick + colour pill per open connection), one tab per connection titled by profile name, per-connection gate via `gate_for`, question queue (connections that ask nothing start first; questions in turn), per-tab failure, cancel-all, retire.
- `src/ui/app.rs`: fields `run_on`, `run_on_picker`, `mod run_on`, picker shown in `update`.
- `src/ui/app/view.rs`: `Run on…` button in editor bar (when >1 connection open); `show_confirm` continues the queue and marks a declined tab; `show_tab` pub(super).
- `src/ui/app/run.rs`: `request_cancel` cancels the whole run first.
- `src/ui/app/events.rs`: `retire_run_on` after draining events.
- `src/ui/app/tests/run_on.rs` (new) + `mod run_on` in tests/mod.rs: 3 tests (own gates + refusal/decline do not stop others; failure only in its tab; cancel stops all incl. waiting and open question).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1423 passed).

## Open
- Merged grid with `connection` column (marked optional in the card) not done.
- Picker lists open connections only; no auto-connect.
- Parameters (`@x`) are not prompted for in Run on…; script runs as typed.
- Picker window has no test.

KANBAN-DONE F-26
