# Q-11 review — code-guidelines, round 1

Checked: `git diff build...HEAD` (src/ui/filter_bar.rs, src/ui/mod.rs). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]`, no dead code, no needless clones; operators come back as `&'static [FilterOp]`, labels as `&'static str`, `match` used throughout.

Findings (minor, not blocking):

- src/ui/filter_bar.rs:~186 (`Drawn::center`) — panic message prints `self.painted.len()` (all painted shapes) as "times `{wanted}` drawn" — misleading when the lookup fails; count the matches of `wanted` instead.
- src/ui/filter_bar.rs:~124 — hover text `"drop this filter"` is an inline literal while the other UI strings (`APPLY`, `CLEAR`) are consts; for consistency make it a const.

VERDICT: accept

KANBAN-DONE Q-11
