# F-01 review — code-guidelines r1

Gate: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` all green. No `#[allow]`, no dead code found. The brief names a `## Standards` section that is not in it; judged against idiomatic Rust and the brief's list.

Findings (all minor, none a defect):

- src/ui/palette.rs:234 `matching_diagnostics` — returns `Vec<String>` via `.cloned()`, and `draw` then borrows them again as `Row::Diagnostic(&str)`. It also runs a `format!` per title per frame while the palette is open. Return `Vec<&str>` (borrow from `self.diagnostics`) to drop the clones. Costs one allocation per title per frame on a UI hot path.
- src/diag/mod.rs:93 vs src/store/db.rs:141 — `ProjectDirs::from("", "", "mssql-ui")` duplicated as a literal. If the app name changes, the diagnostics dir silently diverges from the store dir. Share one helper or constant.
- src/diag/mod.rs:46 `parse` — builds a `Diagnostic` (clones `text` and `name`) before the header is read, and drops it when the header names another engine. Read the header first, build after. Wasted allocation on the `None` path only.
- src/diag/mod.rs:104 `is_permission_error` — `format!` allocates per code per check. Error path only; could use `contains` on a fixed pattern list instead (e.g. `["(code: 297,", …]`).
- src/diag/mod.rs:200 test — scratch dir under `temp_dir()` is removed only on the success path. A failed assertion between `create_dir_all` and `remove_dir_all` leaves it behind. Use a drop guard.

VERDICT: accept

KANBAN-DONE F-01
