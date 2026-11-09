# M-01 review — test-coverage (r1)

Scope: `git diff build...HEAD` (d35bab7). The card puts tests out of scope; every acceptance criterion is a build-level or overseer check, not a unit-testable behaviour.

| AC | Guard that fails if it breaks |
|----|-------------------------------|
| build / clippy / fmt clean | `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (0 tests, as the card's scope intends) |
| `[dependencies]` byte-identical | `diff` of the `[dependencies]` section against the implement brief: identical |
| tree exists and is declared | the compiler fails on any `pub mod` without a file; all 5 `mod.rs` + `lib.rs` declare exactly the architecture tree; no undeclared stray files under `src/` |
| window titled `mssql-ui` | `run_native("mssql-ui", NativeOptions::default(), …)`: eframe uses the app name as the window title when the viewport sets none. The overseer checks this manually; it is UI code, so it is exempt |

Findings: none. No missing test, because no AC is unit-testable and tests are out of scope. No useless test, because none was added.

VERDICT: accept
KANBAN-DONE M-01
