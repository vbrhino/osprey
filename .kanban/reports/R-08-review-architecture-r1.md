# R-08 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `tests/uat/{main,sql,support}.rs`; no `src/`, `Cargo.toml` or other module changes. `App::with_env(ctx, Store, Keychain)` and `Keychain { password, set_password, delete_password }` are used exactly as `architecture.md` (§ test seam) fixes them. Screenshot path `target/uat/<scenario>/<nn>-<step>.png` matches § UAT. Test threading: sleeps happen only on the test thread; the app's DB thread and channels are untouched. `cargo fmt --check` passes.

## Findings

- `tests/uat/support.rs:26,117` — `PASSWORDS` is one process-wide map that `Uat::start` overwrites, keyed by profile id, and every fresh store numbers its profiles from 1. libtest runs `#[test]`s in parallel by default, and nothing in the crate or `architecture.md` requires `--test-threads=1`. Two concurrent scenarios therefore share and clobber the map. That is harmless today because both scenarios are SQL Server, so id 1 maps to the same `MSSQL_TEST_PASSWORD` either way. Once R-09 adds Redis scenarios to this crate, a parallel run can hand id 1 the wrong engine's password and fail at random. Fix: have `Uat` hold a guard of a static scenario lock (e.g. `static RUN: Mutex<()>`, with the guard stored in `Uat` and dropped after the harness), so scenarios run one at a time whatever the runner flags are.
- `tests/uat/support.rs:162,205` — `click_editor` and `sees_exactly` are public helpers beyond the card's list. Both are justified: the editor has no label, and a grid cell must be told apart from a substring of the status line. Note them in `architecture.md` § UAT so R-09 reuses them instead of adding variants. Doc-only; this does not block.

VERDICT: accept
KANBAN-DONE R-08
