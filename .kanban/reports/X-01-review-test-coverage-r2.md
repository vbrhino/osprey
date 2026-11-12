# X-01 review — test-coverage (r2)

`cargo test -q` green (1465 passed). Checked against commit 568eae7.

Fixed:
- move failure path: `a_failed_move_names_both_dirs_and_keeps_what_has_not_moved` (db.rs) — ok.
- absent legacy dir: `no_legacy_data_dir_is_no_move_and_the_legacy_name_is_the_old_app_name` — ok, also pins `LEGACY_APP`.
- both services present: `a_current_password_wins_over_a_legacy_one_and_leaves_it_alone` — ok.
- failed write keeps legacy entry: `a_failed_write_to_the_current_service_keeps_the_legacy_entry` — ok.
- `LEGACY_SERVICE` literal pinned — ok.
- installer cleanup test: not added; accepted, the repo has no installer harness and `bash -n` passes.
- window-title assertion: minor, accepted.

Still open:
- src/store/secrets.rs `remove` — only the happy path is tested. "Current delete fails, legacy delete must still be attempted, first error returned" is untested; replacing the two calls with `?` passes every test and leaves a deleted profile's password in the old service. Add a Vault stub whose `delete(SERVICE, ..)` errors, then assert Err and that the legacy entry is gone.

Not required for accept (cheap while there): `read` returning `Some(password)` when the legacy delete fails (only logged).

VERDICT: rework

KANBAN-DONE X-01
