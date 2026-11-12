# A-04 implement r2

Addresses the low findings of the test-coverage review r1.

## Changed
- `src/ui/app/tests/ai.rs`:
  - `a_tab_whose_profile_was_deleted_counts_as_local_only` now deletes through `app.delete(STORED_PROFILE)` (real path: store delete, link closed, profiles reloaded).
  - new `only_the_profile_decides_what_a_closed_or_unbound_tab_may_ask`: a closed connection of a profile without the rule still lists cloud providers; a tab with `profile_id == None` is local-only.
- No change in `src/ui/app/ai.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1045 passed).

## Open
Nothing.

KANBAN-DONE A-04
