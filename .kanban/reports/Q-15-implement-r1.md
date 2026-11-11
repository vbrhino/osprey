# Q-15 — implement report (round 2, finisher)

Started from `5319c70` (the `build` merge over `20de084` + `197b766`). Finished the card: the
compile error the merge left, the clippy findings, the 5 failing tests, and the acceptance-criteria
tests that were still missing. No redesign.

## Commits on `kanban/Q-15`

- `c1fc4cb` Q-15: merge fixes for the tree panel and clippy
- `7a86f04` Q-15: tests for links per profile, run a question in its own tab

## Code changes

| file | change |
| --- | --- |
| `src/ui/conn_tree.rs` | **outside the card boundary, needed to compile**: the Q-16 merge still read `link.profile.as_ref()`; `Link.profile` is a `Profile` now, so `link_profile` is `link.profile.id` and the test's `Link { profile: profile.clone() }`. Two lines. |
| `src/ui/app.rs` | `Question` gains `tab: u64` (the tab the question was asked in). `run_pending` moved out of the `Connected`/`ContextChanged` arms to after the session has taken the event — the DB thread sends `Connected` and `ContextChanged` in one go (`worker.rs:181-189`), so the run waiting for a connection was never asked for: `link_ready` was still false when `run_pending` ran. Collapsible `if` in `UseFailed`. |
| `src/ui/app/run.rs` | `ask` records the asking tab. Collapsible `if` in `send_explain`. |
| `src/ui/app/view.rs` | `show_confirm` shows the asking tab before it sends, so the answer runs in the tab that asked and on the link it was asked for; new private `show_tab(id) -> bool`. Collapsible `if` in `show_editor_bar`. |
| `src/ui/app/{connection,panels}.rs`, tests | `cargo fmt` (the previous round was not fmt-clean). |

## Test changes

- `tests/mod.rs`: new `open_connection` helper (connect through the app, `Connect` spent, worker
  reports its server); dropped the unused `open_link` (clippy dead-code).
- `tests/panels.rs`
  - `a_new_connection_starts_the_tree_over_and_a_disconnect_empties_it` — **test was wrong**: after a
    disconnect the link and its event channel are gone, so the test can no longer send on the old
    worker. Reconnected through the app on a second fake worker; same bug still caught (tree empty
    after a disconnect, fresh tree on the new connection).
  - `a_late_answer_after_a_disconnect_is_not_taken_into_the_tree` — **test was wrong**: a closed link
    takes its channel with it, so a late answer can no longer reach the app. Replaced by
    `a_tree_answer_belongs_to_the_connection_that_sent_it`: two connections ask the same node under
    the same request id; the answer of one must not fill the other's tree.
  - new `switching_to_a_tab_of_another_connection_shows_that_connections_log` (AC: panels follow the
    active tab's link).
- `tests/run.rs`
  - `a_run_in_a_tab_of_another_connection_is_refused` → `a_question_whose_tab_is_closed_runs_in_no_tab`
    — the old setup (tab bound to a profile that is not open) is now the connect-on-run path, not a
    refusal; the refusal is reached by closing the tab the question was asked in.
  - `a_plan_request_in_a_tab_of_another_connection_is_refused` → replaced by
    `a_run_in_a_tab_of_a_closed_connection_opens_it_and_runs_when_it_is_connected` (AC: run connects
    first, runs when `Connected`/`ContextChanged` arrive). This is the test that caught the
    `run_pending` ordering bug above.
  - new `rows_of_a_query_land_in_the_tab_of_their_connection_while_another_runs` (AC: every link
    drains, rows land in their own tab, both queries run).
- `tests/connection.rs`: new `connecting_a_second_profile_keeps_the_first_open_on_its_own_worker`
  (AC: B joins A, each on its own worker) and
  `disconnecting_closes_the_active_connection_and_keeps_the_results_of_its_tabs` (AC: only the active
  link closes, its tabs keep their rows).
- `tests/gate.rs`: new `answering_the_dialog_after_switching_tabs_sends_to_the_connection_it_was_asked_on`
  (AC: the dialog remembers its link; the run also starts in the tab that asked).
- `tests/tabs.rs`: `a_definition_answer_opens_a_new_tab_titled_after_the_object` — **test was wrong**:
  the source tab is bound to the connection of the tab it came from, so the saved tabs carry
  `profile_id: Some(STORED_PROFILE)`.

Each new test was checked against its bug by mutation (drain only the active link, close every link,
route events by the active profile, skip `sync_shown_link`, drop `show_tab`): all five fail.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `787 passed; 0 failed; 5 ignored` (lib), `2 passed; 43 ignored` (integration — the
ignored ones are the live-server tests; nothing here touched port 1433).

## Open

- Two lines in `src/ui/conn_tree.rs` (Q-16's file) had to change to compile against
  `Link.profile: Profile`; flag for the Q-16 review.
- `show_tab` walks the tab strip because `Tabs` has no lookup by tab id (`src/ui/tabs.rs` is out of
  bounds here). If a `select_by_id` lands in Q-14/Q-24, this helper should use it.
- The guard in `apply_event` that drops events of a link closed earlier in the same frame is now
  defensive only: the channel of a closed link goes with it.
- AC "the connection bar, history, favorites, confirm-writes, catalog, completion, palette and AI
  context follow the active tab's link" is tested through the history list, as the card asks; the
  rest follow the active link by construction (`active_link`, `cached_objects`, `sync_shown_link`).
- Card checkboxes left for the overseer.

KANBAN-DONE Q-15
