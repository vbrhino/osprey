# Y-32 review — test-coverage (r2)

r1 finding 1 — fixed. `pointing_a_saved_profile_at_production_leaves_its_read_only_choice_alone` (src/ui/app/tests/readonly_default.rs) opens a saved writable Test profile, switches it to prod, and asserts Read only stays unticked. Removing the `id.is_none()` guard in src/ui/profiles.rs would fail it.

Fix review: the single test was split into three. Fields are now found by label (`field_index`), not by hard-coded index. The refactor in connection.rs (`open_with_password`, one password read per reconnect) keeps the existing reconnect tests, plus the new no-credentials and deleted-profile cases, covering it. No new defect found.

Ran: readonly tests (57 pass), reconnect tests (10 pass).

VERDICT: accept

KANBAN-DONE Y-32
