# F-22 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green. No `#[allow]`, no `unwrap`/`expect` outside tests, no new dependency, public items documented.

Findings:
- src/ui/app/follow.rs:30-48 — `follows_of` runs every frame in `show_results` and allocates `Vec`s, `String` labels (`format!`) and `there.clone()` per key even when nothing changed — hot path; cheap for few keys, so taste, not a defect. Could cache on the tab when details load.
- src/ui/app/follow.rs:35-40 — `tab.table.is_none()` is a separate early return after the `let-else`; fold it into the pattern (`tab.table.is_some()` guard or `let ... else` on one tuple). Cosmetic.
- src/ui/app/follow.rs:106-117 — filter `type_name` is the source column's type, not the target column's; with differing but FK-compatible types (e.g. `varchar` vs `nvarchar`/`int` vs `bigint`) the literal quoting follows the wrong type. Plausible, low-risk; note only.
- src/ui/app/follow.rs:113-117 — `query.filters.clone()` then reassigning `opened.filters` is needed because `open_table` reuses an existing tab; acceptable, a short comment on why would help (the reuse case is only visible via the third test).

No real defects in this facet.

VERDICT: accept

KANBAN-DONE F-22
