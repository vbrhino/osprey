# X-01 review — test-coverage (r1)

The three named criteria (full legacy move, current store untouched, password migration) each have a test that fails if the behaviour breaks. `cargo test -q` passes, `bash -n install.sh` ok.

Findings:
- src/store/db.rs:~215 `move_legacy_data` — the failure path (a rename or create_dir_all error: error names both dirs, unmoved files stay in legacy, `open_default` returns the error) has no test. Plausible bug: a swallowed error or a half-move that deletes legacy. Test: current path is a file, or a legacy entry collides with a non-empty dir in current, then assert Err, message contains both dirs, legacy files still present.
- src/store/db.rs:~215 — no test for "legacy dir absent → Ok, nothing created" (`!legacy.is_dir()` branch). A first-run user would otherwise get an empty current dir or an error. Cheap to add.
- src/store/secrets.rs:~92 `read` — no test that a password present under both services returns the current one and leaves the legacy entry alone. A bug that prefers legacy (or overwrites current with legacy) passes today.
- src/store/secrets.rs:~92 `read` — no test that a failing `set` to the new service returns Err and keeps the legacy entry (data-loss guard: delete must not run after a failed set). Needs a failing Vault stub.
- src/store/secrets.rs:~92 `read` — no test that a failed legacy delete still returns `Some(password)` (only logs). Also covers `NoEntry` on neither service → `None`; the existing `found`/`gone` tests cover only the helpers.
- src/store/secrets.rs:~112 `remove` — test covers only the happy path. The "first failure reported, but both deletes attempted" behaviour (current fails, legacy must still be tried) is untested; swapping to `?` would pass.
- install.sh / install.ps1 — the old-install cleanup (`rm -f mssql-ui` bin/desktop/icon, `mssql-ui.app`) has no test, and the script mentions `OSPREY_BASE_URL` "(tests)" but the repo has no installer test. The card's grep criterion allows "their tests" for the cleanup; none exist. Add a shell test that seeds a fake old install in a temp HOME, runs install.sh against a local base URL, and asserts the old files are gone and the new ones present, plus the archive-name regexp matching `osprey-<ver>-<target>` and not `mssql-ui-*`. Without it the cleanup and archive pattern can break silently.
- src/main.rs:~10 — window title `Osprey` is not asserted anywhere; AC1 is only manual. Low risk (title is a literal in two places); acceptable if a constant shared by `with_title`/`run_native` is not worth it. Minor.
- src/store/db.rs:~340 (`default_path` test) asserts the dir `osprey`, good; but nothing asserts `LEGACY_APP == "mssql-ui"` / `LEGACY_SERVICE == "mssql-ui"`. A typo in either legacy constant silently disables migration and no test fails (the migration tests pass their own paths/seed with the constant itself in secrets.rs, and the db tests never use `LEGACY_APP`). Add a literal assertion, as done for `profile--1` in the ignored keychain test.

VERDICT: rework

KANBAN-DONE X-01
