# A-17 review — test-coverage (r2)

`cargo test -q`: 1425 + 2 passed.

r1 findings:
- singular/plural untested — fixed: `plural` removed; labels are fixed ("lines: N, batches: N, statements: N"), no branch left.
- `GO n` semantics unpinned — fixed: `counts_are_of_what_runs` asserts `GO 3` → 3 batches, trailing `;` not counted (statements: 6).
- counts on Override kind — fixed: that test uses `ConfirmKind::Override`.

New code: `statements_in` is covered through both count tests (semicolon split, trailing empty segment). Unlexable-batch branch (0 statements) is unasserted; minor, not a defect.
No new defects.

VERDICT: accept

KANBAN-DONE A-17
