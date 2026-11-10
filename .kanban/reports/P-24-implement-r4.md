# P-24 — implement, round 4 (rework of the three findings)

Branch `kanban/P-24`, on top of `8a0da1e`:

- `6a083cf` P-24: every tab carries an id the app compares; the results area no longer counts tabs per frame
- `f80ca81` P-24: the result-too-large branch is reachable in a test without filling 4 GiB

## Finding 1 — tab identity

- `src/ui/tabs.rs`: `Tab` gains `pub id: u64`. `Tabs` holds `next_id`, raised for every tab it
  creates — restored ones from the store, `add()`, and the fresh tab left by closing the only tab.
  The free `new_tab` is now the `Tabs` method `fresh_tab`, which hands out the id.
- `src/ui/app.rs`: `ShownTab { address, tabs }` and `tab_address` are gone; `results_of: u64` is the
  id of the tab the results area belongs to. `show_plans` compares `tab.id == active` instead of
  pointer addresses.
- `src/ui/app/view.rs`: `show_tab_results` compares `self.tabs.active().id`.
- Tests:
  - `ui::tabs::tests::every_tab_keeps_an_id_no_other_tab_of_its_tabs_ever_had` — two tabs of one
    title have different ids, and an id of a closed tab never comes back with `add()` or with the
    fresh tab left behind.
  - `ui::app::tests::tabs::closing_another_tab_keeps_the_results_area_of_the_tab_on_screen` —
    closing a tab that is not the one on screen keeps its selected result tab, its open cell, its
    sampled widths and its `query_sql`.
  - `ui::app::tests::tabs::closing_a_tab_and_adding_one_leaves_the_new_tab_a_fresh_results_area` —
    close + add: the new tab starts at its first set, without the closed tab's widths, cell or
    script.

Mutation checks (each mutation makes exactly the intended test fail):

| mutation | fails |
|---|---|
| `show_tab_results` resets every frame | `closing_another_tab_keeps_the_results_area…` |
| identity back to `ptr::from_ref(active).addr()` | `closing_a_tab_and_adding_one…` (3/3 runs, the freed address is reused) |
| ids from `tabs.len() + 1` | `every_tab_keeps_an_id…` |

## Finding 2 — no `tabs.saved()` per frame

Dropped with the ids: `show_tab_results` reads `self.tabs.active().id`, no count, no clone of the
titles and buffers. No `Tabs::len()` added — nothing asks for it.

## Finding 3 — the `CapacityError` branch in a normal test

- `src/ui/app.rs`: `App::append_limit` (`ARENA_LIMIT = u32::MAX as usize` in the app, smaller in a
  test) and `append_rows(set, rows, limit)`, which refuses a set whose cell text would pass the
  limit before `ResultSet::append` would wrap its `u32` offsets. The check is the same rule
  `append` applies, so production behaviour is unchanged.
- Test `ui::app::tests::tabs::a_set_that_grows_past_the_app_limit_fails_the_query_in_its_tab`
  (not ignored): with `append_limit = 4`, a chunk that no longer fits fails the query in the tab
  that ran it (`result too large` in the tab and in the session status), leaves the rows that fit,
  and `tabs.finish()` stops that query's later events — a late `Rows` and `QueryDone` under the same
  id neither add rows nor relabel the failure, and the status line says `result too large`.
- The 4 GiB test `a_result_too_large_fails_the_query_in_its_tab` is kept as `#[ignore]`; it still
  passes: `cargo test --release -- --ignored a_result_too_large` → 1 passed.
- Mutation checks: dropping `tab.status = Failed(..)`, `session.status = Failed(..)` or
  `tabs.finish()` from the branch each fails the new test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

`~/.cargo/bin/cargo` (not on PATH). Green: fmt no changes, clippy no warnings,
`592 passed; 0 failed; 4 ignored` in the lib target, plus the integration targets (2 passed,
43 ignored). Working tree clean after the two commits; nothing pushed.

## Left open

- Nothing from the three findings. The reviews' other points stay overruled per the brief.
- `append_limit` is a plain private field, not `#[cfg(test)]`: the pre-check it feeds is the rule
  `append` already applies, so production takes the same path a test drives.

KANBAN-DONE P-24
