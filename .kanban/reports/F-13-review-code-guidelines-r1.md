# F-13 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: clean. No `#[allow]`.

- src/ui/app/aggregate.rs:96 — `aggregate_text(&mut self)` mutates nothing — take `&self`.
- src/model/aggregate.rs:100 — `out.push_str(&format!(..))` allocates a temporary String — use `write!(out, ..)` (`std::fmt::Write`) or one `format!`.
- src/model/aggregate.rs:75 — `number(text)` still runs for every cell after `numeric` is false (guard sits after the call) — wasted parse on hot path; check `numeric` first, `break`-style skip.
- src/ui/app/aggregate.rs:74 — `order.and(tab.order.as_ref().map(..))` is opaque — `order.is_some().then(..).flatten()` or a `match` reads clearer.
- src/ui/app/aggregate.rs:84 — `set.clone()` copies the whole arena on the UI thread at every selection change (shift-arrow repeats); same as `sort.rs:88` precedent, so not a defect, but this is the costliest line for the 1M-cell criterion.

VERDICT: accept

KANBAN-DONE F-13
