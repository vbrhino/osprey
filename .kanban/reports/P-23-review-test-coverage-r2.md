# P-23 review — test-coverage, round 2

Scope: the round-1 findings against `4d3e871`. `cargo fmt --check` and `clippy -D warnings` are clean, and `cargo test` passes: 499 passed, 0 failed, 47 ignored, across all test binaries.

Each fix was checked by mutating a throwaway copy of HEAD and running `cargo test --lib ui::tabs`.

| r1 finding | Fix | Mutation | Result |
|---|---|---|---|
| `:94` only tab closed while running | `closing_the_only_tab_while_it_runs_leaves_no_query_running` | delete `self.running = None` | fails |
| `:101` active tab right-most or middle | `closing_the_shown_tab_shows_the_one_beside_it` | drop `.min(len - 1)` | fails |
| `:102-106` close to the right of running | `closing_a_tab_on_the_right_keeps_the_running_tab_running` | `running > index` → `running != index` | fails (underflow panic) |
| `:448` pin of set `i` | `pin(1)` of two sets, asserts `Result 1` and the cell `9` | `sets.get(i)` → `sets.first()` | fails |
| `:460` clock only checks the length | compared with `Local::now()` before and after, `%H:%M` | — | fixed |
| `:332-333` duplicate assertions | removed | — | fixed |
| `:235-243` rename untestable (not blocking) | two egui-driven rename tests | drop `trim()`; request focus every frame | both fail |

## Findings

None. The fixes do not add a test that catches nothing. The new strip helpers (`strip`, `center_of`, `double_click`, `keys`) are test-only.

VERDICT: accept
KANBAN-DONE P-23
