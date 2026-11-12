# V-02 review — code-guidelines (round 1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all pass. No `#[allow]` added.

## Findings

1. `src/ui/app/paused.rs.bak:1` — stray backup committed (`git ls-files` tracks it). It is a stale copy of `paused.rs` that differs only at line 166 (`fetch_update` vs `try_update`), so it is dead code and misleading. Remove it from the branch.
2. `src/ui/app/paused.rs:129-156` — five `bool` flags (`more, all, stop, yes, no`) resolved by an `if / else if` chain. Prefer one `Option<BarAction>` enum set in the closure and a `match` on it. Brief asks for `match` over if-chains; also removes the impossible-state flags.
3. `src/ui/app/paused.rs:84` — `paused_rows(&mut self)` needs only `&self` (`pause_of`, `tabs.running` read). Needless `&mut` blocks borrowing from callers (e.g. `export.rs:103` has to call it before the menu closure).
4. `src/ui/app/paused.rs:57-59` and `74-80` — the "pause belongs to the current running query" check is written twice. Extract one helper.
5. `src/ui/app.rs:265,514` — `std::collections::BTreeMap` spelled inline twice; import it with the other `use` lines.
6. `src/ui/app/run.rs:381` — no blank line between `start_query`'s closing brace and the doc comment of `start_allowance` (neighbouring items are separated). Cosmetic; rustfmt does not enforce it.
7. `src/ui/app/paused.rs:41-51` — `format_count` allocates two `String`s per frame while the bar/menu is open. Not a hot path; low priority (could write straight into the label).

## Verdict
Finding 1 is a real defect (dead tracked file); the rest are small.

VERDICT: rework
KANBAN-DONE V-02
