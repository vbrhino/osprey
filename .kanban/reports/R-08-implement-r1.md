# R-08 implement r1

## Changed (only `tests/uat/*`)
- `tests/uat/main.rs` — test crate `uat`.
- `tests/uat/support.rs` — `Uat::start(scenario, profiles)`: temp store under `std::env::temp_dir()` (removed on drop), profiles saved through `Store::save_profile`, `Keychain` stand-in whose `password` reads a static map filled by `start` from `MSSQL_TEST_PASSWORD` / `REDIS_TEST_PASSWORD` (set/delete are no-ops; OS keychain never touched), harness via `App::with_env`.
  Helpers: `click`, `right_click` (both wait up to 10 s for a node labelled exactly so), `type_text`, `key(egui::Key)`, `wait_for(text, timeout)` (panics with every visible label/value), `sees`, `shot` (wgpu render → `target/uat/<scenario>/<nn>-<step>.png`).
  Extra: `click_editor` (editor has no label: found by role `MultilineTextInput`), `sees_exactly` (grid cell vs. substring), `mssql_server()` (None when `MSSQL_TEST_PORT` unset, panics on 1433).
- `tests/uat/sql.rs` — both scenarios, `#[ignore]`, early return without `MSSQL_TEST_PORT`, refuse 1433.
  - `browsing_a_table_shows_its_first_thousand_rows`: `Demo tst` → `demo_shop` → `sales` → `Tables` → `orders`; asserts `1000 rows in`, column `status`, a status cell.
  - `a_read_only_production_profile_refuses_a_delete`: right-click `Demo prod` → `New query`; DELETE → `read-only connection: DELETE is not allowed`; new tab → `SELECT COUNT(*) AS n …` → `1 rows in`, column `n`, cell `1` and no `0`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (lib 889 passed, 5 ignored; all other targets ok, 0 FAILED).

UAT, after `cargo run --example seed_fixtures` (MSSQL 50000 orders, Redis 54 keys, ES seeded):
`MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 … cargo test --test uat -- --ignored --test-threads=1`
→ `test result: ok. 2 passed; 0 failed` (4.7 s).

Screenshots:
- target/uat/browsing_a_table_shows_its_first_thousand_rows/01-profile-listed.png
- target/uat/browsing_a_table_shows_its_first_thousand_rows/02-connected.png
- target/uat/browsing_a_table_shows_its_first_thousand_rows/03-database-open.png
- target/uat/browsing_a_table_shows_its_first_thousand_rows/04-schema-open.png
- target/uat/browsing_a_table_shows_its_first_thousand_rows/05-orders-browsed.png
- target/uat/a_read_only_production_profile_refuses_a_delete/01-profile-listed.png
- target/uat/a_read_only_production_profile_refuses_a_delete/02-connected.png
- target/uat/a_read_only_production_profile_refuses_a_delete/03-delete-typed.png
- target/uat/a_read_only_production_profile_refuses_a_delete/04-delete-refused.png
- target/uat/a_read_only_production_profile_refuses_a_delete/05-order-still-there.png

## Open
- `.cargo/config.toml` points every worktree at one shared `target-dir` (`~/.cache/mssql-ui-target`). With concurrent sessions, `cargo test` there ran a lib built from another branch (2 foreign `key_tree` tests failed, `+` button unnamed). All verification above ran with `CARGO_TARGET_DIR` set to a private dir. Overseer: consider per-worktree target dirs.
- "Sends nothing" is shown by the refusal text plus the follow-up count = 1; no hook into the worker's command channel from a UAT.
- Navigation needs one step beyond the card: `sales` → `Tables` → `orders`.
- The refused DELETE is still written to the query history (app behaviour, out of scope).

KANBAN-DONE R-08
