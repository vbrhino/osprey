# Q-07 review — code-guidelines (r2)

fmt, clippy `-D warnings` clean; 625 tests pass; no `#[allow]`.

r1 findings:
- NaN/inf total order — fixed: `x.total_cmp(y)` in `compare`, fallback branch gone, doc says so.
- `Key::Text` doc — fixed: now states case-folded in Text, bytes otherwise, incl. unparseable Number cells.
- `(*a) as usize` parens — fixed: `keys[*a as usize]`.
- `kind` in `compare`, `to_ascii_lowercase` alloc — taste, left as is; acceptable.

New defects from the fix: none. (`total_cmp` orders `-0` before `0`; irrelevant for server output, not a defect.)

VERDICT: accept

KANBAN-DONE Q-07
