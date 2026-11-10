# N-13 — implement report (r1)

## Changed files

- `src/store/history.rs` (only file touched, +415 lines) — implemented exactly the interface from
  `.kanban/architecture.md`:
  - `HistoryEntry { id, sql, last_run, run_count, favorite }`
  - `Store::record_query` — trims, returns `Ok(())` on blank SQL, single
    `INSERT … ON CONFLICT (server_name, "database", sql) DO UPDATE SET last_run = excluded.last_run,
    run_count = run_count + 1` (so `first_run` and `favorite` survive a re-run).
  - `Store::history` — `WHERE server_name = ? AND "database" = ? AND sql LIKE ? ESCAPE '\'`,
    `ORDER BY favorite DESC, last_run DESC, id DESC LIMIT ?`. `limit: usize` is passed as
    `i64::try_from(limit).unwrap_or(i64::MAX)` (rusqlite has no `ToSql` for `usize` without the
    non-default `fallible_uint` feature).
  - `Store::set_history_favorite`, `Store::delete_history` — keyed on `id`, missing id is `Ok`.
  - private helpers `row_to_entry` and `contains` (wraps the filter in `%…%`, escaping
    `\`, `%`, `_` with `\`).
  - 9 tests in `#[cfg(test)] mod tests`, each with a one-line bug comment:
    `record_query_counts_the_same_sql_and_keeps_first_run_and_favorite`,
    `record_query_trims_the_sql_into_one_entry`, `record_query_skips_blank_sql`,
    `history_covers_only_its_own_server_and_database`,
    `history_orders_favorites_first_then_newest_then_latest_id_and_cuts_at_limit`,
    `history_filter_is_a_case_insensitive_substring`,
    `history_filter_matches_wildcards_literally`,
    `set_history_favorite_changes_only_its_entry`, `delete_history_removes_only_its_entry`.

No `Cargo.toml`, no other module, no public item beyond the architecture's signatures. Hosts in tests
are `example.test` / `other.example.test`; no server connection anywhere (SQLite in-memory only).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Result: green.

- `cargo fmt` — no changes left after the run.
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings.
- `cargo test -q` — lib: `174 passed; 0 failed; 2 ignored`; bin/example/integration: `0 passed; 0 failed`,
  `22 ignored` (live tests), `2 passed`. Exit 0.

One test failed while writing (expected order of the case-insensitive filter assertion: rows with equal
`last_run` come back id-DESC); the test expectation was wrong, the code was right — fixed the assertion.

## Commit

`d0cd106 N-13: Store: persistent query history per database` on `kanban/N-13` (not pushed).

## Left open

- Nothing in scope. Callers (`ui/app.rs` N-19 recording, `ui/history.rs` N-18 panel) are other cards.
- Note for reviewers: `run_count` is read as `u32`; a hand-edited row above `u32::MAX` would fail the
  whole list. Not reachable through `record_query` (a `run_count` that high needs 4.3 billion runs),
  so no clamp and no test for it.

KANBAN-DONE N-13
