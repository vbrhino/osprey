# F-02 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (Diagnostic library), clippy `-D warnings` clean, diag unit tests pass (12).

Scope: five new files under `diagnostics/mssql/` (header `title/engine/needs`, `delta-key` only on waits), five `BUNDLED` entries in `src/diag/mod.rs`, test adjustments, live tests. No other module, `Cargo.toml` or `lib.rs`/`mod.rs` touched; no new abstractions, traits or threading changes.

Findings:

- `src/diag/mod.rs` / `src/ui/app/tests/diag.rs` — the existing tests used "Locks" as the example user script; renamed to "Mine" because the bundled title now collides. Necessary, in scope. No action.
- `diagnostics/mssql/locks.sql:17-22` — object/index names resolve only for the current database (`DB_ID()` guard), so locks in other databases show `object`/`index` NULL. Acceptable for a DMV-based script (sys.objects is per database); `database` column is present so rows stay interpretable. Not a defect.
- `diagnostics/mssql/index-usage.sql:16` — `last_read` ignores `last_user_lookup`. Cosmetic; criteria do not name it.

No actionable architecture defects: file layout, header format, gate compatibility (bundled-script gate test covers all seven), engine keying and `delta-key` usage match the Diagnostic library section.

VERDICT: accept

KANBAN-DONE F-02
