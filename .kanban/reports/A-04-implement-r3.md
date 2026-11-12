# A-04 implement r3

- Merged `build`; one conflict in `src/ui/app/ai.rs` (`ask_ai`). Kept build's split (`permitted_provider`, `start_ai_request`, `default_provider`, `plan_context`) with A-04's rule: `ai_local_only()` reads the tab's stored profile, deleted/unbound profile = local-only.
- `permitted_provider` and `default_provider` read `ai_local_only()` into a local first (borrow fix).
- `src/ui/app/tests/ai.rs`: `a_waiting_plan_prompt_is_checked_again_when_it_is_sent` flips the stored profile's `ai_local_only` (the rule no longer reads the open link).
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green.
- Open: nothing.

KANBAN-DONE A-04
