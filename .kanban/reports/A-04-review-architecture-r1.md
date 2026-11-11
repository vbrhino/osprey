# A-04 review — architecture (r1)

Checked: `git diff build...HEAD` (src/ui/app/ai.rs, src/ui/app/tests/ai.rs); fmt, clippy -D warnings, tests all pass.

- Scope: only the two files of the card change; no Cargo.toml / mod.rs / lib.rs touched. No new traits, generics or abstractions.
- Rule moved from `active_link().profile` to the stored profile of `tab.profile_id` (`self.profiles`); unknown or absent profile → local-only (`is_none_or`). One source of truth for both listing (`ai_panel`) and refusal (`ask_ai`).
- Threading: no change; refusal still happens before context read / command send, on the UI thread.
- `ai_local_only` now takes `&mut self` only because `Tabs::active()` is `&mut`; callers hoist it to a local to satisfy the borrow. Acceptable, not a defect.
- Both acceptance tests present and exercise the real `ai_frame` / `apply_ai_action` path.

No actionable findings.

VERDICT: accept
KANBAN-DONE A-04
