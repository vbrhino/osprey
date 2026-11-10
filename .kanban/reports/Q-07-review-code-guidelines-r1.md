# Q-07 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (624 pass) all clean. No `#[allow]`, no dead code.

Findings:

- src/model/sort.rs:~88 (`compare`, Number/Number arm) — `x.partial_cmp(y).unwrap_or(Ordering::Equal)` — `f64::parse` accepts `"nan"`, `"NaN"`, `"inf"`; NaN then compares Equal to everything, which is not a total order. `sort_by` may panic ("does not correctly implement a total order", Rust ≥1.81) or give arbitrary order. Use `x.total_cmp(y)` (no fallback branch), or turn NaN into `Key::Text` in `keys_of`.
- src/model/sort.rs:~52 (`sort_order`) — `keys[(*a) as usize]` — needless parentheses/deref noise; write `keys[*a as usize]`. Also the `if descending { ordering.reverse() } else { ordering }` can be `if descending { ordering.reverse() } else …` kept, but `compare(..)` could take the pair swapped (`let (a, b) = if descending {(b, a)} else {(a, b)}`) — taste, skip.
- src/model/sort.rs:~64 (`Key::Text` doc) — "compared ignoring case in a Text column, as it is in any other" — wrong: only a Text column folds case (the tests say so). Doc misstates behaviour; fix to "Cell text: folded to lower case in a Text column, byte order otherwise; also the unparseable cells of a Number column".
- src/model/sort.rs:~99 (`compare`) — `kind` is re-checked on every comparison (~20M per million rows) and threaded through `compare` only to pick fold vs byte order. Minor hot-path cost, correct as is; optional: encode the choice in the key (e.g. `Key::Folded(&str)` vs `Key::Text(&str)`) so `compare` needs no `kind`. Taste, not a defect.
- src/model/sort.rs:~28 (`value_kind`) — `to_ascii_lowercase()` allocates a `String` per call; not hot (once per column) but `match` on `eq_ignore_ascii_case` or lowercasing only the short prefix is avoidable. Taste.

Only the first finding is a real defect (possible panic / wrong order on `nan`/`inf` text in a Number column); the rest are doc accuracy and taste.

VERDICT: rework

KANBAN-DONE Q-07
