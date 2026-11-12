# F-11 review — test-coverage, round 1

`cargo test -q`: pass.

AC coverage:
- local-only never calls remote: `src/ui/app/tests/ai.rs` — default-remote pick, no-local-provider, re-check on Send. Each fails if the gate breaks. OK.
- prompt viewable before sending: `the_plan_prompt_is_shown_before_it_is_sent_and_sent_as_shown` — nothing sent on prepare, text drawn, Send ships the shown text. OK.
- budget + no actual claims on estimated: `src/ai/plan.rs` budget and estimated tests. OK.

Findings (none block an AC):
- src/ai/plan.rs tests — warnings, missing-index lines and properties (dop, grant, CE) are never asserted present. Dropping the "Warnings:" or "Missing indexes:" block passes every test; the card scope names both. Add one test with a warning and one missing index, assert both appear.
- src/ai/plan.rs `skew` — only the actual > estimate path (100×) is tested. The actual < estimate path and the zero-row branch ("one side is zero rows") are untested; a swapped comparison there goes unnoticed.
- src/ai/plan.rs budget test — final `cut(&out, BUDGET)` makes `<= BUDGET` hold regardless of the operator budgeting; only the costliest-survives assert tests that logic. The "… N more operators" trailer is not asserted, so the TRAILER reserve is untested.
- src/ui/app/plan_ai.rs `show_plan_prompt` Cancel — no test that Cancel drops the prompt and sends nothing. Regression would leave the window stuck or send. Send is likewise only exercised via `send_plan_prompt`, not the button.
- src/ui/app/view.rs button index — only one plan in the button test; the per-plan index mapping (second plan's button explains the second plan) is untested.
- src/ui/app/ai.rs `default_provider` — empty provider store (PROVIDER_GONE message) is untested; only the LOCAL_ONLY message is.

VERDICT: accept
KANBAN-DONE F-11
