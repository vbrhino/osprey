# Z-01 — implement report (round 2)

Round 1: architecture **accept**, code-guidelines **accept**, test-coverage **rework**. This round
answers the four test-coverage findings and the two taste notes from code-guidelines.

One commit: `c721967 Z-01: tests for the retry rule, the None login and the import difference; the
auth choice names its authentication`. Nothing pushed.

## Findings answered

**TC-1 — "never retried without a click" had no non-ignored test.** Two added, both run by
`cargo test`:

- `src/ui/app/tests/connection.rs` — `a_refused_login_opens_no_connection_and_is_never_retried`:
  a saved SQL Server profile on `Auth::Windows` (`ACME\ada`) connects through the fake DB worker;
  the worker answers `ConnectFailed`; then frames plus `poll_health(0.0 / 61.0 / 1_000.0)` past the
  minute. Asserts the attempt was exactly one `Command::Connect`, that nothing further is asked of
  that worker (`sent.try_iter().count() == 0`), that no link is left, and that no second worker was
  spawned (`workers.last().is_none()`).
- `src/ui/app/tests/test_connection.rs` — `a_refused_windows_test_dials_once`: new `Refusing` stub
  (accepts a connection, counts it, hangs up) and a Windows profile form; one click on
  *Test connection* dials exactly once and 30 further frames dial nothing. The form's test runs the
  real probe, so this is the button path, not a fake.

**TC-2 — weak auth assertions in `src/conn/config.rs`.** The settings test now compares the full
`format!("{:?}", AuthMethod::sql_server("app", "pw"))` instead of a prefix, and
`to_tiberius_logs_in_with_a_sql_login_for_a_profile_on_no_authentication` covers `Auth::None`
falling to the SQL login (an older file can carry it; `AuthMethod::None` would be refused before
the login).

**TC-3 — the hint was never shown to be conditional.** `a_sql_server_form_offers_windows_and_saves_it`
now asserts `DOMAIN\user` is **not** drawn while the choice still reads `SQL Server login`, before
picking Windows.

**TC-4 — the import conflict path.** `src/store/transfer.rs` —
`replacing_a_profile_with_a_windows_one_drops_the_stored_password`: same folder, name, host, port
and user (`ACME\ada`), only the authentication differs; `Choice::Replace` must answer
`PasswordChange::Erase`, not `Keep`.

Mutation checks (then reverted):

- dropping `old.cfg.auth == new.cfg.auth` from `same_server` → TC-4's test fails.
- making the `DOMAIN\user` hint unconditional → TC-3's test fails.

## Taste notes (code-guidelines)

- `draw_auth_choice` no longer derives `Auth` from display strings: the choices are
  `&[(Auth, &str)]` per kind, so the label and the authentication it selects sit together and the
  click handler is one assignment.
- `src/ui/app/tests/es.rs` / `redis.rs`: the profile is bound once and `cfg.auth` set on it, instead
  of calling `es_profile(..)` / `redis_profile(..)` twice in one update expression.

## Files changed this round

`src/conn/config.rs`, `src/store/transfer.rs`, `src/ui/profiles.rs`,
`src/ui/app/tests/connection.rs`, `src/ui/app/tests/test_connection.rs`,
`src/ui/app/tests/es.rs`, `src/ui/app/tests/redis.rs`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -q -- -D warnings && cargo test -q
```
clean: 1640 lib tests + 3 + 2 + 7 + 16 in the other targets, 0 failed.

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```
`107 passed; 0 failed` (99 s). Also `--test live_es` 19 passed and `--test live_redis` 31 passed.
The release-only sort perf test did not fail in debug.

## Left open

- `connect::validate` still accepts a Windows user without a `DOMAIN\` (architecture review noted
  it; not in the card's acceptance criteria — a follow-up card if the owner wants it refused).
- `conn::config` imports `store::profiles::Auth` (both reviewers noted the layering). Kept: it is
  what architecture.md draws, and `conn/probe.rs` already imports `store::profiles::Kind`. Moving
  `Auth` next to `Kind` in `engine` is a one-line relocation if the overseer prefers it.
- `cargo test --test uat` not run: it needs the seeded `demo_shop` fixtures; its fixtures only
  changed with the round-1 field move.
- Nothing pushed; no PR.

KANBAN-DONE Z-01
