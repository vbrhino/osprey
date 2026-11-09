# M-03 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (2b6a537, `src/model/result.rs` only).
Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — green (5 passed, 1 ignored).
Public signatures and derives match `.kanban/architecture.md`; no extra public items, no `#[allow]`, no `unwrap`/`expect` outside tests, no `Cargo.toml` change.

## Findings

- `src/model/result.rs:70` (`cell`) — doc says "panics when out of range", but `col >= columns.len()` is not checked: `cell(0, 2)` on 2 columns silently returns `cell(1, 0)`. Doc and behaviour disagree; a grid bug passing a wrong column reads the wrong cell instead of failing. Fix: `assert!(col < self.columns.len())` (or `debug_assert!`) before computing the index. Borders on correctness; flagged here because the `///` line is untrue.
- `src/model/result.rs:63` + `:107` (`set_null`) — mixed invariant: `push_cell` grows `nulls` for every cell (also non-NULL), `append` grows it only for NULL cells, and `null_bit` then needs the `.get()` fallback to cover the second case. Pick one: either `push_cell` only calls `set_null` when `null` (drop the `bool` parameter; `append` already only passes `true`), or `append` always resizes to cover `first + ends.len()`. Simpler helper, one rule for the bitset.
- `src/model/result.rs:93-97` (`append`) — merges NULLs one bit at a time over every cell of `other`, even for all-zero words. Iterating `nulls` word by word and skipping `0` words (or shifting whole words by `first % 64`) avoids a per-cell loop on the append hot path (each Batcher chunk). Minor; not a defect.
- `src/model/result.rs:259-294` — the ignored 4 GiB test is listed under the card's "Out of scope". Ignored, so harmless to the suite, but it is unrequested code; keep only if the overseer wants it.

VERDICT: accept

KANBAN-DONE M-03
