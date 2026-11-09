# M-12 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (only `src/ui/session.rs`).
Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass (68 passed, 2 ignored).

Checked and clean: `apply` is one `match` on `Event` with guards, with no `if let` chains; events move into state without clones; the `Rows` hot path allocates no `String`; no `#[allow(..)]`; no dead code.

## Findings (non-blocking, taste)

- src/ui/session.rs:110-112 — `while self.sets.len() <= set_index { push(default) }` grows the vec by hand. Idiomatic form: `if set_index >= self.sets.len() { self.sets.resize_with(set_index + 1, ResultSet::default); }`. It is one call with one reallocation and states its intent directly.
- src/ui/session.rs:121-131 — `add_rows` uses a `too_large` bool and then an `if / else if let`. It would read more directly as `match` on the append outcome, or with an early `return` after setting `Failed`. Readability only.

VERDICT: accept
KANBAN-DONE M-12
