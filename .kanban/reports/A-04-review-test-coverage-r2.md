# A-04 review — test-coverage (r2)

Re-review of the r1 findings against 751b675. `cargo test -q ai` passes.

- r1 #1 (deleted-profile test bypassed the real path): fixed. The test now calls `app.delete(STORED_PROFILE)`.
- r1 #2 (no test for a tab with `profile_id == None`): fixed. `only_the_profile_decides_what_a_closed_or_unbound_tab_may_ask` sets `profile_id = None` and asserts the cloud provider is not offered.
- r1 #3 (no test that a closed free profile keeps its cloud providers): fixed. The same test closes the link of a profile without the rule and asserts the cloud provider is still offered.

No new defects from the fix.

VERDICT: accept

KANBAN-DONE A-04
