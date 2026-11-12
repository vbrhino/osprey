# A-04 review — test-coverage (r3)

Re-review at 63e8186 (merge of `build`). Full `cargo test -q` passes (1297 passed).

- r2 fixes still hold after the merge: `delete(STORED_PROFILE)` real path, unbound tab (`profile_id = None`), closed free profile keeps cloud providers.
- Merge-touched tests adapted correctly: `connect_local_only` sets the rule on the stored profile; `the_local_only_rule_refuses_nothing_else` and `a_waiting_plan_prompt_is_checked_again_when_it_is_sent` flip the stored profile, so they still fail if the rule reads from the wrong source.
- Acceptance tests present: `a_local_only_profile_stays_local_only_after_the_connection_closed` (listing + refused request after disconnect), `a_tab_whose_profile_was_deleted_counts_as_local_only`.

No new defects.

VERDICT: accept

KANBAN-DONE A-04
