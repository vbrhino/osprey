# A-04 review — architecture (r3)

Re-review after the `build` merge (63e8186). Diff `build...HEAD`: `src/ui/app/ai.rs`, `src/ui/app/tests/ai.rs` only; no other module, Cargo.toml, lib.rs/mod.rs.

- `ai_local_only` reads the stored profile of `tab.profile_id`; unbound or deleted profile → local-only (`is_none_or`). Single rule, used by panel listing, `permitted_provider`, `default_provider`; so `send_plan_prompt` and the request path are covered.
- `&mut self` on `ai_local_only` is forced by `Tabs::active(&mut self)`; the `let local_only = …` hoists are borrow fixes, no new abstraction.
- Merge kept build's split (`permitted_provider`, `start_ai_request`, `default_provider`); no trait/generic added. No threading change.
- Tests cover both acceptance criteria (closed connection, deleted profile) plus free/unbound cases.
- fmt, clippy -D warnings, tests pass.

No actionable findings.

VERDICT: accept

KANBAN-DONE A-04
