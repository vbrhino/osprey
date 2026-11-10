# N-01 review — test-coverage (r1)

Scope judged: `git diff build...HEAD` (5f706fa): Cargo.toml +3, Cargo.lock (adds only), `src/lib.rs`, four `mod.rs`, 11 one-line `//!` files. No logic, no tests added.

Gates run: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (88 + 2 pass, 8 ignored).

Per acceptance criterion:
- AC1 build/clippy/fmt/test green: the gates are the check; verified.
- AC2 exactly three dependency lines: checked against `.kanban/briefs/N-01.md` (identical). `Cargo.lock` diff has no removed lines, so existing pins hold. Pinning `=x.y.z` plus the lock file is the guard. A unit test cannot check a manifest.
- AC3 every module-tree file exists and is declared: every file in `.kanban/architecture.md` §Module tree exists and has its `pub mod`. An undeclared file would still compile, but cards N-04..N-18 each fill one of these files and their tests catch a missing `mod` line. A test here would be coverage-only, which the brief forbids.

Findings: none. The card has no behaviour that a test could pin. Adding tests would break the "no test for coverage only" standard.

Note, outside this facet: `store/mod.rs` and `ui/mod.rs` declare their modules alphabetically, not in architecture order. `rustfmt` (`reorder_modules`) forces that order, and existing `mod.rs` files follow it too. Not a defect.

VERDICT: accept

KANBAN-DONE N-01
