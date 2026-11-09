# M-05 — Connection settings and their tiberius Config

You implement card M-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `ConnConfig` in `src/conn/config.rs` exactly as in `.kanban/architecture.md`. Acceptance criteria in the card.

## Constraints
- Build with `tiberius::Config::new()` and its setters: `host`, `port`, `database`, `authentication(tiberius::AuthMethod::sql_server(user, password))`,
  `trust_cert()`, `encryption(tiberius::EncryptionLevel::Required | Off)`.
- Tests can only observe `get_addr()` and `display_name()`; test those. Do not test setter calls.

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/client/config.rs` — the `Config` setters and `get_addr`.

## Boundaries
Only `src/conn/config.rs`.

## Acceptance criteria
- [ ] `to_tiberius().get_addr()` is `host:port` for the given host and port
- [ ] `display_name()` is `user@host:port/db` with a database and `user@host:port` without
- [ ] `to_tiberius` sets SQL Server authentication (user/password), the database only when `Some`, `trust_cert()` only when `trust_cert`, and encryption `Required` when `encrypt` else `Off`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# M-05 — review test-coverage r1

Scope: `git diff build...HEAD` (only `src/conn/config.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` are clean: 18 passed, 1 ignored.

AC1 (`get_addr`) and AC2 (`display_name`, with and without a database) are covered. The fixture uses non-default values (`db.internal`, 14330), so a dropped setter falls back to `localhost:1433` and the test fails. All 3 tests each catch a distinct bug.

## Findings

- `src/conn/config.rs:58-93` — **AC3 has no test at all.** Nothing tests SQL auth, database-only-when-`Some`, `trust_cert()`-only-when-`trust_cert`, or `Required`/`Off`. The implement report says only `get_addr`/`Debug` are observable. That is true, but `Debug` is enough: tiberius 0.13 `Config` derives `Debug` (`tiberius-0.13.0/src/client/config.rs:29`), and its fields print readably:
  `database: Some("…")` / `None`; `encryption: Required` / `Off`; `trust: TrustConfig { …, bypass: true|false }`; `auth: SqlServer(SqlServerAuth { user: "sa", password: <redacted> })`. Without a test, every one of these breaks silently.
- `src/conn/config.rs:37-41` — **the `encrypt = false` → `Off` branch is the riskiest gap.** tiberius's default with `rustls` is already `EncryptionLevel::Required` (`config.rs` `Default`). So a bug that drops the `encryption(..)` call, or hard-codes `Required`, still passes with the all-`true` fixture. The user would then get TLS forced when they turned it off. Needed: a test with `encrypt: false` that asserts `encryption: Off`, and one with `encrypt: true` that asserts `Required`.
- `src/conn/config.rs:34-36` — **`trust_cert` is the same.** The fixture only ever uses `true`. Needed: `trust_cert: false` → `bypass: false`, and `true` → `bypass: true`. Otherwise an unconditional `config.trust_cert()` (which silently disables certificate validation) goes unnoticed.
- `src/conn/config.rs:30-32` — **database on the tiberius side.** No test checks `database: Some("WideWorldImporters")` for `Some`, or `database: None` for `None`. The `display_name` tests do not cover `to_tiberius`.
- `src/conn/config.rs:33` — **authentication.** Assert that the Debug output contains `SqlServer(SqlServerAuth { user: "sa"`. This catches a dropped `authentication(..)` call, which leaves `AuthMethod::None`, and a swapped user. The password is redacted from `Debug`, and `Config` has no `PartialEq` or getter for auth, so `user`/`password` swaps cannot be seen from outside the crate. That residual limit is acceptable; note it in the test comment rather than leaving all of AC3 untested.

Suggested shape: one helper `fn dbg(c: &ConnConfig) -> String { format!("{:?}", c.to_tiberius()) }`, then about 4 tests with `contains` assertions:
- the all-`true` fixture
- a negated fixture (`encrypt: false`, `trust_cert: false`, `database: None`)

These assertions depend on tiberius's Debug format. `Cargo.toml` pins `=0.13.0`, so an upgrade breaks them loudly, not silently.




