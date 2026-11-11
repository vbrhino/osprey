# Q-14 — implement r1

## Changed

| File | What |
| --- | --- |
| `src/ui/tabs.rs` | the card: `Tab.profile_id`, `Tab.key`; `Tabs::running` is now a per-connection list `Vec<(profile_id, tab_index, query_id)>`; `add_for`, `open_key`, `open_table(profile_id, ..)`, `start(profile_id, query_id) -> bool`, `running(profile_id, query_id)`, `finish(profile_id)`, `disconnected(profile_id)`; `saved()`/`new(saved)` carry `profile_id`; `add()` opens on the connection of the tab shown; strip spins every running tab |
| `src/ui/app.rs` | `tab_profile_id()` (connected profile id, `0` when it has none); `streaming`, `finish_tab`, `show_plans`, `add_rows` pass it; `Event::Disconnected` now calls `tabs.disconnected(profile_id)` (id taken before `connected` is cleared) instead of `end_running_tab("disconnected")` |
| `src/ui/app/run.rs` | `send_run`/`send_explain` pass the id; `start` returning false sets `run_error` "this tab belongs to another connection", sends nothing, and leaves the session on its previous query status (so the refusal does not leave the session "Running" and block every later run); `record(&sql)` moved behind the accepted start so a refused run is not filed in the history |
| `src/ui/app/view.rs` | `query_status` looks the running tab up under the connected profile |
| `src/ui/app/tests/{mod,tabs}.rs` | compile fix only: `APP_PROFILE: i64 = 0` const (test apps connect without a stored profile) at the six `tabs.running` call sites |

No `Cargo.toml`, no new dependency, no `#[allow(..)]`, no `unwrap()`/`expect()` outside tests.

## Public API (as fixed in architecture.md)

`start` returns `bool` per the card's acceptance criterion (architecture.md prints it without a return
value); everything else is the signature in the interface block, nothing added beyond it.

## Tests added (src/ui/tabs.rs)

- `add_for_binds_a_tab_and_the_saved_tabs_keep_that_profile` — a tab that reopens without its profile runs on whichever connection is open
- `add_binds_the_new_tab_to_the_connection_of_the_tab_shown` — `+` forgetting the connection of the tab it was opened next to
- `two_connections_run_a_tab_each_and_finish_ends_only_theirs` — one running slot for all tabs, or the second connection ending the first's run
- `start_refuses_a_tab_bound_to_another_connection` — a run sent to another connection's tab
- `disconnected_ends_the_run_of_its_connection_and_keeps_its_rows` — ending every run, or leaving a spinner turning
- `disconnected_keeps_the_failure_a_tab_found_itself` — "disconnected" overwriting the reason the user needs
- `the_same_table_on_two_connections_opens_two_tabs` — one table tab for the whole app
- `open_key_reuses_the_key_tab_of_its_connection_only` — key tabs mixed across connections, or a new tab per click

Existing tests were only re-pointed at the new signatures (`PROFILE` const in the tests module).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; `693 passed; 0 failed; 5 ignored` (lib), `2 passed` (doc/integration),
`43 ignored` (live tests, not run — no server touched).

Committed on this branch: `42266eb Q-14: Tabs bound to a profile; running per connection`. Not pushed.

## Left open

- The app still has one connection (`connected: Option<Profile>`), so every call site passes that one
  id; routing events per link and the "not connected" state of a restored tab whose profile is not open
  is Q-15.
- `open_key` leaves the editor empty: filling it with `kv::reply::view_command(key, kind)` needs the
  key's type and belongs to Q-23.
- No app-level test for the refusal: the brief bounds changes elsewhere to the compile fix. The rule
  itself is tested in `tabs.rs`; the app path (run_error text) is untested.
- `close()` of the only tab leaves a tab with no connection (as before); whether it should inherit the
  closed tab's profile is a Q-15 UI call.

KANBAN-DONE Q-14
