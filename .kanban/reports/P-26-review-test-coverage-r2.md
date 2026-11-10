# P-26 review — test-coverage, round 2

`cargo test -q tasks`: 10 pass.

R1 findings:
- Optimize/Format/Explain loose substrings — fixed: `every_task_carries_its_own_instruction` pins all four texts whole (`assert_eq!`), covering every AC clause.
- Unclosed non-SQL final block — fixed: `an_unclosed_block_of_another_language_yields_nothing`.
- Empty-context branch — fixed: `prompt_of_an_empty_context_holds_rules_and_task_only` (whole-string assert).

No new defects in the added tests.

VERDICT: accept

KANBAN-DONE P-26
