# Review brief M-05 — facet: test-coverage

You review ONE facet of card M-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want one struct for my connection settings that turns into a tiberius Config, so that the form and the DB thread share one shape.

## Scope

- `src/conn/config.rs`: `ConnConfig`, `to_tiberius`, `display_name`, tests

## Out of scope

- Windows/integrated auth
- named instances / SQL Browser
- ADO connection strings
- persisting configs

## Acceptance criteria

- [ ] `to_tiberius().get_addr()` is `host:port` for the given host and port
- [ ] `display_name()` is `user@host:port/db` with a database and `user@host:port` without
- [ ] `to_tiberius` sets SQL Server authentication (user/password), the database only when `Some`, `trust_cert()` only when `trust_cert`, and encryption `Required` when `encrypt` else `Off`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
