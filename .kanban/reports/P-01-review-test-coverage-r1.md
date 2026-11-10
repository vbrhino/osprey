# P-01 review — test-coverage (r1)

Scope checked: `git diff build...HEAD` (Cargo.toml, Cargo.lock, lib.rs, 4× mod.rs, 16 one-line `//!` files). No logic, no tests added.
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.

Per criterion:
- Build/clippy/fmt/test green — verified by running them; no test needed.
- `[dependencies]` gains exactly three lines — `Cargo.toml:19-21` match `architecture.md:19-21` (`serde_json =1.0.154`, `rfd =0.18.0`, `roxmltree =0.21.2`). A config fact, not behaviour; a unit test would only restate the manifest.
- Every module-tree file exists and is declared — enforced by the compiler: each `pub mod x;` fails the build if `x.rs` is missing. Reverse direction (file present but undeclared) is not compiler-checked; verified by hand against `architecture.md:149-200`: all 16 new files are declared, `ai` is in `lib.rs`.

Findings: none. No behaviour in this card, so no missing tests; no tests added, so none that catch nothing.

VERDICT: accept
KANBAN-DONE P-01
