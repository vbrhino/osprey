# Y-54 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. `value_view.rs` holds no `ResultSet`; nothing to change there.

Findings:
- src/ui/doc_view.rs:287-293 (`Held::holds`) and the comment at :283-285 — the doc comment is wrong: a live `Weak` keeps the `Arc` allocation, so its address cannot be reused by a later set. The "mistaken for a later one that took its memory" case cannot happen. The `upgrade()` per frame (atomic CAS) buys nothing over `Weak::ptr_eq`. Use `Weak::ptr_eq(held, &Arc::downgrade(set))`, or drop the upgrade and fix the comment. Same wrong premise in the comment on test `another_set_answers_with_another_document` (the test itself still passes and is harmless). Minor: misleading comment plus a needless atomic op per frame.
- src/ui/doc_view.rs:290-292 — `held` shadowed inside the closure (`|held| held.upgrade().is_some_and(|held| ..)`); readability only. Goes away with the fix above.

No dead code, no `#[allow]`, no needless clones.

VERDICT: accept

KANBAN-DONE Y-54
