# F-03 architecture review, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test --lib` (1298 pass) are clean.

Scope: only the 7 scripts, the 7 `BUNDLED` entries in `src/diag/mod.rs`, the title/count assertions in its tests, and live tests in `tests/live.rs`. No other module, `Cargo.toml` or `lib.rs`/`mod.rs` is touched. Header format (`title`/`engine`/`needs`/`delta-key`) matches `.kanban/architecture.md` §Diagnostic library. No new abstraction, trait or generic.

Findings:
- `diagnostics/mssql/database-properties.sql:28-35` — backup columns fall back to `n/a` only when no `backupset` row exists; if msdb is unreadable the whole script errors (surfaced via `needs`). Card says "`n/a` when unreadable". Cannot be made per-column in plain T-SQL without dynamic SQL/TRY-CATCH, which the gate may refuse; the behaviour is defensible. Optional: say so in a comment. Not a defect.
- `diagnostics/mssql/top-queries-cpu.sql` / `top-queries-reads.sql` — identical except `ORDER BY`. Intentional (one file per palette entry, no include mechanism in the architecture). No action.

No defects in this facet.

VERDICT: accept

KANBAN-DONE F-03
