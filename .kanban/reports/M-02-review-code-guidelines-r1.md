# M-02 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/sql/batch.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` (9 passed) are all green. There is no `#[allow]`, no `unwrap`/`expect`, and no public items beyond the signature in architecture.md. The doc matches architecture.md word for word.

## Findings (minor, non-blocking)

- `src/sql/batch.rs:117-119` — `flush` calls `self.batch.trim()` twice, once for the emptiness check and once for the copy. Bind it once: `let t = self.batch.trim(); if !t.is_empty() { self.batches.push(t.to_owned()) }`. Doing the work twice is redundant.
- `src/sql/batch.rs:26,62,101-102` — every char is copied into `line` and then copied again into `batch`. Tracking the line's start byte offset (`char_indices`) and slicing `&script[start..end]` would remove the `line` buffer and its second copy. This is not a hot path, because each script is split once per Execute, so this is taste and not a defect.

No defects in this facet.

VERDICT: accept

KANBAN-DONE M-02
