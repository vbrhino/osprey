# V-02 implement r2

## Changed (code-guidelines findings)
1. `src/ui/app/paused.rs.bak` removed from the branch.
2. `src/ui/app/paused.rs`: the five bool flags became `enum BarAction` and a `match`.
4. `src/ui/app/paused.rs`: one helper `follows` for "session still runs this query".
5. `src/ui/app.rs`: `BTreeMap` imported.
6. `src/ui/app/run.rs`: blank line before `start_allowance`.

## Not changed
- 3: `paused_rows` keeps `&mut self`: `Tabs::active` and `Tabs::running` take `&mut self` and `src/ui/tabs.rs` is outside the boundaries.
- 7: `format_count` allocation left (not a hot path).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1448 lib tests pass).

KANBAN-DONE V-02
