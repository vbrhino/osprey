# P-15 review — code-guidelines (r3)

Re-review of r2 findings against HEAD bd209c7 (`src/ui/complete.rs`).
Checks: `cargo fmt --check` ok, `cargo clippy --all-targets -- -D warnings` ok, `cargo test -q` ok (306 passed), release `complete` incl. ignored ok (20 passed). No `#[allow(..)]`.

## Fixed
- Double `named(..)` scan: `Trigger::Columns(Vec<&CatalogObject>)` now carries the objects; `complete` reuses them.
- `statement` borrows: `&[Token] -> &[Token]`, no `to_vec`.
- Backward word scan: one `word_start`, used by `word_before`, `part_before`, `word_around`.
- `Trigger<'a>` holds `Option<&'a str>` schema; no clone.
- `unquote` returns `Cow`, allocates only for an escaped closer; `Reference<'a>` holds `Cow`s accordingly.
- `trigger` is a slice-pattern `match`; `is_dot`/`is_comma` helpers; guard precedence (`a || b && c`) is correct.
- `Match::candidate(self)` by value.
- Comment check precedes tokenizing.

## New defects from the fixes
None found.

VERDICT: accept

KANBAN-DONE P-15
