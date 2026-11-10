# P-01 — review: architecture (r1)

Scope checked: `git diff build...HEAD` against `.kanban/architecture.md` (Libraries, Module tree).

- Cargo.toml: exactly `serde_json =1.0.154`, `rfd =0.18.0`, `roxmltree =0.21.2` added — matches the Libraries table. Cargo.lock adds only rfd, roxmltree, pollster, objc2-uniform-type-identifiers (serde_json already resolved transitively).
- lib.rs, model/mod.rs, store/mod.rs, ui/mod.rs, ai/mod.rs declare every module of the tree; all 16 new files exist with one `//!` line, no logic, no other module touched.
- `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` green (247 passed).

Findings:
- src/store/mod.rs:1 — module doc still reads "profiles, history and favorite tables" while the module now also declares `settings`, `tabs`, `ai` — stale doc; non-blocking, the owning cards (P-02/P-22/P-28) or a later touch can update it.

VERDICT: accept
KANBAN-DONE P-01
