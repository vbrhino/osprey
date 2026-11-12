# A-20 review — code-guidelines (r1)

fmt, clippy -D warnings, tests: all clean.

- src/ui/editor.rs:150-152 — doc of `show` still says "Ctrl+L", "Ctrl+Shift+L", "Ctrl+Space" (also :72,:78,:87,:91,:206); code now binds COMMAND for L and adds Alt+Space — docs state a stale truth (guideline: documentation is current truth).
- src/ui/app/tests/catalog.rs:26-28, tests/redis.rs `pressed_ctrl_p`, tests/tree.rs `ctrl_t_opens_…` — names/docs say Ctrl but events are COMMAND; rename to match.
- src/sql/batch.rs:169 — test comment "`GO 3` was a syntax error on the server" is history, not current truth; reword.
- src/ui/editor.rs:299-300 — `a | b` on bools is deliberate (both shortcuts must be consumed) but unmarked; a one-line comment prevents someone "fixing" it to `||`.

No defects (no dead code, no #[allow], no needless clones beyond the per-repeat batch copy, which is required).

VERDICT: accept
KANBAN-DONE A-20
