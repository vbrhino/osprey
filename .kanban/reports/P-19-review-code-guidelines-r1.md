# P-19 review: code-guidelines (r1)

Checked: `git diff build...HEAD` (src/model/plan.rs only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean. No `#[allow]`, no dead code, no needless clones. The brief has no Standards section, so I judged against idiomatic Rust only.

Findings (taste only, none blocking):

- src/model/plan.rs:~99 `actual_rows` collects the counters into a `Vec` just to test emptiness. A single iterator with a `fold` or `Option` accumulator avoids the allocation. Cold path; optional.
- src/model/plan.rs:~64 `rel_ops` allocates a `Vec` per recursion level, and `node` re-collects it. An iterator or an accumulator parameter would avoid that. Plan sizes are small; optional.
- src/model/plan.rs:~110 `warnings` and `actual_rows` repeat the `is_element()` check that `has_tag_name` already implies. Redundant, harmless.

VERDICT: accept

KANBAN-DONE P-19
