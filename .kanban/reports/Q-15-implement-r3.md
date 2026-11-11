# Q-15 — implement report (round 3: review findings)

Both r2 test-coverage findings closed. Tests only — the r1 guards were right, they were just
untested.

## Commit on `kanban/Q-15`

- `6878a94` tests for the status line and the override of a background connection

## Finding 1 — untested `is_active` guards

New `panels::a_background_connection_says_nothing_in_the_status_line` (two connections, tab of the
first on screen):

- the shown connection's `UseFailed` **is** on the status line;
- the background connection's `UseFailed` is **not**;
- the background connection's `Connected` does not wipe the shown connection's `use_error`.

New `panels::a_background_connection_keeps_its_store_failures_to_itself` covers the other two
guards: with `db_settings` refusing every insert and `favorite_tables` gone, the background
connection's `ContextChanged` says neither "confirm writes is not saved" nor "favorites are not
shown"; the shown connection's `ContextChanged` says both.

Helpers added in `tests/mod.rs`: `status_says(app, text)` and `store_that_reads_no_favorites(store)`
(next to the existing `store_that_takes_no_settings`).

## Finding 2 — the override assertion in the gate test

`gate::answering_an_override_after_switching_tabs_allows_the_write_on_that_connection_only` now
ticks the override on connection 58 after it connects and asserts it **survives** answering
connection 57's question — so it fails when the answer spends overrides on links other than the one
it was asked on.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: `795 passed; 0 failed; 5 ignored` (lib), `2 passed; 43 ignored` (integration,
live-server ignored). Nothing touched port 1433.

Mutation checks, each failing exactly its own test: drop the `UseFailed` guard, drop the `Connected`
guard, let `load_confirm_writes` and `reload_favorites` write the status line for any link, and let
`send_run` spend the override of every link.

## Open

- Unchanged from r2: `TAB_OF_ANOTHER_CONNECTION` is a backstop with no reachable path; `show_tab`
  walks the strip until `tabs.rs` gets a lookup by id; `src/ui/conn_tree.rs` (Q-16) carries two
  lines of this card's `Link.profile: Profile` change.
- Card checkboxes left for the overseer.

KANBAN-DONE Q-15
