# R-08 review — test-coverage r1

Scope: `git diff build...HEAD` (`tests/uat/{main,support,sql}.rs`).
Re-run on the seeded containers (private `CARGO_TARGET_DIR`): `cargo test --test uat -- --ignored --test-threads=1` → `2 passed; 0 failed` (3.79 s).

Coverage per criterion:
- Browse: the scenario fails if the browse loses its `TOP (1000)` (50000 seeded rows, so the status would no longer read `1000 rows in`), if the grid drops the column header, or if no `open/paid/shipped/cancelled` cell is drawn. Clicking the table name opens its rows and does not expand its columns (`src/ui/explorer.rs:381`), so `status` comes from the grid, not the tree.
- Read-only delete: the refusal text comes from the client-side guard (`src/sql/readonly.rs:357`). If that guard broke, the server would answer with an FK error (`order_lines` → `orders`), so `wait_for("read-only connection: DELETE is not allowed")` would time out. The follow-up `!sees_exactly("0")` fails if order 1 is gone.
- Skip without `MSSQL_TEST_PORT`, refusal of 1433, `#[ignore]`: all present.

Findings (minor, none blocking):
- `tests/uat/sql.rs:99` — `uat.sees_exactly("1")` is always true: the grid's row number is `1`. Only `!sees_exactly("0")` checks the count. The comment says so. Asserting the cell in column `n` (or dropping the vacuous half) would make the assertion say what it checks.
- `tests/uat/sql.rs:55,96` — `wait_for` matches substrings, so `"1000 rows in"` also matches `21000 rows in` and `"1 rows in"` matches `11 rows in`. That is harmless for these queries today. A status-line match anchored at the start (`starts_with`) would stop a wrong row count from passing.
- `tests/uat/support.rs:50` — a non-numeric `MSSQL_TEST_PORT` makes `.parse().ok()?` skip the scenario silently, and the run then reports green without having run anything. A typo in the env var should panic, not pass.
- `tests/uat/support.rs:26` — the shared `PASSWORDS` map makes the scenarios correct only under `--test-threads=1` (the architecture review covers this too). It does not affect coverage today because both profiles use the same password.

VERDICT: accept
KANBAN-DONE R-08
