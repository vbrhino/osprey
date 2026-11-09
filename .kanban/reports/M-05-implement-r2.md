# M-05 — implement r2 (rework of r1)

## Changed

- `src/conn/config.rs` (+45 / -5) — only file touched. No `Cargo.toml`, no other module.
- Commit `1e80618 M-05: address review: tiberius Config settings tests, port doc` (branch-local, not pushed).

## Findings addressed

| Finding | Fix |
|---|---|
| test-coverage: AC3 untested (auth, database-only-when-`Some`, `trust_cert()`-only-when-`trust_cert`, `Required`/`Off`) | two new tests asserting on `format!("{:?}", cfg.to_tiberius())`: `to_tiberius_applies_every_setting_the_config_asks_for` and `to_tiberius_leaves_the_settings_the_config_does_not_ask_for` |
| test-coverage: `encrypt: false` → `Off` never observed (tiberius defaults to `Required`) | negated fixture (`encrypt: false`) asserts `encryption: Off`; positive fixture asserts `encryption: Required` |
| test-coverage: `trust_cert` only ever `true` | `bypass: true` in the positive test, `bypass: false` in the negated one |
| test-coverage: database on the tiberius side | `database: Some("WideWorldImporters")` positive, `database: None` negated |
| test-coverage: authentication | positive test asserts `auth: SqlServer(SqlServerAuth { user: "app"`; the doc comment on the `tiberius_debug` helper records the residual limit (password is `[REDACTED]` in `Debug`, `Config` has no `PartialEq`/getter, so a wrong password is not observable from outside tiberius) |
| architecture + code-guidelines (non-blocking): port doc claimed "1433 is the default" while `Default` gives 0 | reworded to "TCP port to connect to; SQL Server's usual port is 1433, `Default` gives 0." |

Fixture values are now non-secret-looking (`user: "app"`, `password: "pw"`); `display_name` assertions updated to match.

## Test evidence (mutation check, not just green)

With the implementation deliberately broken — `encryption(if true { … })`, unconditional `trust_cert()`,
unconditional `database("WideWorldImporters")`, `AuthMethod::None` — the two new tests fail
(`3 passed; 2 failed`). Restored, all pass. So the assertions are load-bearing, not tautological.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt`: no changes.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test -q`: `20 passed; 0 failed; 1 ignored` (ignored = M-03's 4 GiB capacity test). 5 tests in `conn::config`.

## Open / for the overseer

- Brief tension, resolved in favour of the review: the brief said "tests can only observe `get_addr()` and
  `display_name()`; do not test setter calls", while the test-coverage review required `Debug`-based
  assertions for AC3 and the rework instruction said to fix them. The new tests assert on tiberius's
  `Debug` text, which is stable only because `Cargo.toml` pins `=0.13.0` — an upgrade breaks them loudly.
- Nothing else open. `ConnConfig::default()` still has `port: 0` (derive fixed by architecture.md);
  filling in 1433 is M-11's `ConnectForm::new`, and validating it is M-11's `validate`.

KANBAN-DONE M-05
