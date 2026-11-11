# R-10 — implement report (r2, rework on review findings)

Commits on this branch: `9a20f1e` (r1 implementation), `0800c0f R-10: tests pin the classifier per
engine, its blank lines and the Redis gate routing` (this round). Not pushed.

## Round 1 verdicts

architecture: accept (one non-blocking note on the `Kind::default()` fallback). code-guidelines:
accept, no actionable findings. test-coverage: three findings, all addressed here.

## Changed files (r2)

- **`src/engine/mod.rs`** — three tests added to `engine::tests`, no production change:
  - `each_kind_classifies_in_its_own_language` — direct test of AC 3 on the method: Mssql `SELECT 1`
    Ok / `DELETE FROM t` → `Err("DELETE is not allowed")`; Redis `GET a` Ok / `SET a 1` →
    `Err("SET can change data or block the server")`.
  - `a_redis_script_is_classified_line_by_line_to_its_last_line` — all-read multi-line script Ok;
    write on the last line refused with that command's reason.
  - `blank_lines_are_not_redis_commands` — `"GET a\n\n  \nGET b\n"` Ok and `""` Ok (the
    non-empty-line rule of AC 3).
- **`src/ui/app/tests/redis.rs`** — `a_redis_read_on_a_confirming_database_runs_without_asking`:
  a Redis profile on a database with confirm-writes on runs `GET a` without a dialog and sends it
  with `allow_write` off. `GET a` is what makes it bite: the SQL classifier refuses it as a
  statement start, so routing the gate by anything other than the profile's kind opens a write
  dialog and the command never reaches the server.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: fmt clean, clippy clean with `-D warnings`, `cargo test -q` →
`902 passed; 0 failed; 5 ignored` for the lib (was 898, +4 new tests), integration/example targets
`2 / 6 / 10 passed`, rest ignored.

Each new test was checked against the bug it names (mutate → run → revert, tree back to the
committed state):

| mutation | test that fails |
|---|---|
| `check_read_only` match arms swapped (Mssql↔Redis) | the three classifier tests |
| Redis loop returns after the first line | `a_redis_script_is_classified_line_by_line_to_its_last_line` |
| `is_empty()` skip dropped in `check_kv_script` | `blank_lines_are_not_redis_commands` |
| `App::kind` → `Kind::default()` | `a_redis_read_on_a_confirming_database_runs_without_asking` |

## Left open

- `App::kind` still answers `Kind::default()` when no link is open (run.rs). Every caller has
  already checked the link is open; the architecture reviewer called it non-blocking and R-12's
  `Backend::kind()` replaces it. The routing itself is now pinned by the app test above.
- The actual-plan path in `run.rs` keeps its `is_kv()` guard (`NO_PLAN_FOR_REDIS`) — R-11 replaces
  the `is_kv` call sites; a Redis plan never reaches the gate, so no test there.
- `Caps` is not read anywhere yet; `Kind::Elastic`, `ALL: [Kind; 3]` and the ES classifier come
  with R-18.

KANBAN-DONE R-10
