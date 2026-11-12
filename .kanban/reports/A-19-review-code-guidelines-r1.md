# A-19 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/model/export.rs:~229-262 — `write_csv`/`write_tsv` repeat the BOM, NULL-token and guard match; `csv_field(.., "", ..)` header calls pass a dummy empty prefix. Taste-level duplication, pre-existing shape; not a defect.
- src/model/export.rs:~96 (`export_with` vs `export`) — two entry points; `export` is still used by copy/grid callers, so not dead. No action.
- src/model/export.rs `is_json_number` — allocates a `serde_json::Value` per numeric cell on the typed-JSON path. Cheap enough (only when `typed`, numeric columns); acceptable.
- src/ui/app/export.rs:167 — `self.export_options.clone()` clones a small struct once per export; needed to move into the thread. Fine.

No clippy suppressions, no dead code, borrows used (`&ExportOptions`, `&str` prefix), `match` used over `if let` chains.

VERDICT: accept

KANBAN-DONE A-19
