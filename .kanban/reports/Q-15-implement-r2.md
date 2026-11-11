# Q-15 — implement report (round 2: review findings)

Fixed the architecture and test-coverage findings from r1. No redesign.

## Commits on `kanban/Q-15`

- `46aaa1c` review round 1: link state per connection, the asking tab runs the confirmed script
- `cd8127f` the AI context borrows the catalog of its own connection
- `6c5630d` a background connection changes only its own state

## Architecture findings

1. **background link wrote the window's state** — `src/ui/app.rs` `apply_event`: `ContextChanged`
   now reloads the query log and clears `use_error` only when the link is the tab on screen's
   (`App::is_active`, read from the tabs themselves); `Connected` clears `use_error`,
   `settings_error` and `definition_error` only then; `UseFailed` sets `use_error` only then.
   Same rule in `run.rs::load_confirm_writes` (the setting is stored on the link, its read failure
   only reaches the status line for the link on screen) and `run.rs::show_confirm_writes_of`, and in
   `panels.rs::reload_favorites` for `favorites_error`. Test:
   `panels::a_background_connection_that_moves_does_not_replace_the_log_on_screen`.
2. **`with_link`** — deleted (`connection.rs`). All 8 callers now use `link_mut(profile_id)` /
   `link(profile_id)` directly: no `Vec` remove/insert per event, no window where `self.link(id)`
   returns None, no link lost on a panic. `link_index` stays (the `apply_event` guard and
   `close_link`).
3. **`show_tab`'s result ignored** — `view.rs::show_confirm` now
   `if !self.show_tab(question.tab) { self.run_error = Some(TAB_GONE); return; }`: the confirmed
   script runs in the tab that asked, or nowhere. New `run.rs` const
   `TAB_GONE = "the tab that asked for that run is closed"`. `show_tab` no longer clones every tab
   buffer for a count — it walks the strip and stops where the tab it shows stops changing.
4. **`active` mirror / getter-with-side-effect** — `active_profile_id` renamed to
   `sync_active_tab` (21 call sites), docs on `active_link` / `sync_active_tab` say which reads the
   mirror and who refreshes it, and `is_active` reads the tabs directly for the event path.
5. **files outside the card** — unchanged from r1: `src/ui/link.rs` (`profile: Profile`, per
   architecture.md) and two lines in `src/ui/conn_tree.rs` (Q-16) that only keep it compiling.
   **Q-16 must not undo `Link.profile: Profile`.**

## Test-coverage findings

1. `connection::disconnecting_closes_the_active_connection_and_keeps_the_results_of_its_tabs` now
   asserts `disconnect_sent(&sent_shop)` and `!disconnect_sent(&sent_orders)` (new helper in
   `tests/mod.rs`) before the worker's `Disconnected` is simulated.
2. new `connection::connecting_an_open_profile_reuses_its_link_and_its_worker` — `links.len() == 1`,
   no second worker, session survives.
3. new `run::a_held_run_does_not_start_in_a_tab_the_user_switched_to` and
   `run::a_held_run_dies_with_the_connection_that_never_opened` — both `run_pending` guards, each
   asserting `no_run_sent` after the `Connected`/`ContextChanged` drain.
4. new `gate::answering_an_override_after_switching_tabs_allows_the_write_on_that_connection_only` —
   `ConfirmKind::Override`, `allow_write: true` on the original worker only, the other connection
   runs nothing and keeps no override.
5. behaviour decided (see arch 3): the confirmed script runs in the asking tab or nowhere. New
   `run::a_confirmed_run_starts_in_the_tab_that_asked_and_not_the_tab_on_screen` covers the
   same-connection case; `a_question_whose_tab_is_closed_runs_in_no_tab` now asserts `TAB_GONE`.

## Code-guidelines findings taken along (verdict was accept)

- `ai.rs::ai_context` borrows the catalog of its own link instead of `to_vec`-ing it (and no
  `DbKey` clone); `links` and `tabs` are disjoint fields, so the borrow holds.
- Not taken: the `session.context.clone()` DbKey clones (`panels.rs:47`, `run.rs:413,501`) — small,
  and the surrounding calls need `&mut self`; and the `apply_event` match shape (style only).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: `793 passed; 0 failed; 5 ignored` (lib), `2 passed; 43 ignored` (integration, live-server
ignored). Nothing touched port 1433.

Every new test was checked by mutation: drop the history guard, drop the `run_pending` tab guard,
keep `pending` in `close_link`, let `connect` open a second link, drop `show_tab` from
`show_confirm`, let `disconnect` ask every link — each mutation fails exactly its own test.

## Open

- `TAB_OF_ANOTHER_CONNECTION` (`run.rs`) is now a backstop for `Tabs::start`'s contract: with the
  asking tab always shown first, no reachable path sets it, so no test covers it.
- `show_tab` still walks the strip; a `Tabs` lookup by id would replace it — `tabs.rs` is out of
  bounds for this card.
- `src/ui/conn_tree.rs` (Q-16) keeps two lines of this card's change; flag for the Q-16 review.
- Card checkboxes left for the overseer.

KANBAN-DONE Q-15
