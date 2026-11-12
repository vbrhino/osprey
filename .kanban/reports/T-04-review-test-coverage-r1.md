# T-04 review — test-coverage (r1)

`cargo test -q` passes.

Criteria vs tests:
- Redis link holds no Explorer: covered at `Tree::new` level by `each_engine_holds_only_its_own_tree`. It iterates `Kind::ALL`, so a swapped arm or a new engine fails it. Catches the real bug.
- Exhaustive `tree()` match: compiler-enforced, plus the same test.
- No `Kind::`/`caps()` in conn_tree.rs: structural, no test needed.
- Existing tree tests: only constructors and accessor calls edited (es.rs, catalog.rs use `explorer_mut()`/`indices_mut()`, unavoidable).

Findings (minor, non-blocking):
- src/ui/tree.rs:~37 — `Tree::reset` and `Tree::apply` delegation untested. A wrong arm (e.g. `Keys => {}`) passes every test; the old code reset all three trees on disconnect (app.rs:~644), and nothing asserts a Redis/ES link's tree is reset there. Add one test: fill each tree kind, `reset()`, assert it asks again (`request()` is Some).
- src/ui/tree.rs — `keys_mut` has no caller outside the one test; fine, but the app-level path (`open_link` for `Kind::Redis` → `Tree::Keys`) is untested. `open_link` passes `kind` to `Tree::new`; a test opening a Redis profile and asserting `link.tree.explorer_mut().is_none()` would pin criterion 3 end to end.

VERDICT: accept
KANBAN-DONE T-04
