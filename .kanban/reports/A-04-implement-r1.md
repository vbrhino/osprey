# A-04 implement r1

## Changed
- `src/ui/app/ai.rs`: `ai_local_only` reads the stored profile of the active tab's `profile_id` (`self.profiles`); no tab profile or unknown profile → local-only. Now `&mut self`; callers hoist the value before borrowing `ai_providers`.
- `src/ui/app/tests/ai.rs`: `connect_local_only` also marks the stored profile; `the_local_only_rule_refuses_nothing_else` clears the flag for its second step; new tests:
  - `a_local_only_profile_stays_local_only_after_the_connection_closed`
  - `a_tab_whose_profile_was_deleted_counts_as_local_only`

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1044 passed).

## Open
- A tab with `profile_id == None` (never connected) is also local-only (fail closed).

KANBAN-DONE A-04
