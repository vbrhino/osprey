# P-15 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/ui/complete.rs` (no `Cargo.toml`, `lib.rs`, `mod.rs`; `pub mod complete;` was already in `ui/mod.rs`). `Candidate`, `complete` and `identifier_at` match the signatures in `.kanban/architecture.md` exactly. The module is pure: no I/O, no threads, no channels, no egui. It reuses `sql::lex::tokenize` and `db::catalog::{CatalogObject, quote_ident}` and does not copy them. It adds no traits, generics or public types beyond the contract. `cargo fmt --check`, `clippy -D warnings` and the tests pass; the ignored 1 000×20 timing test passes in release.

## Findings

None in this facet.

## Outside this facet (for the code/test reviewers, not blocking here)

- `src/ui/complete.rs:491` — `is_word_char` rejects digits, so `word_before` stops at a digit. Typing `t1` or `Order2` returns an empty filter and an empty range, so accepting inserts the candidate next to the word instead of replacing it. This breaks the AC "the returned range is that word". The doc comment ("First character of a name") does not match how the function is used, which is for every character of the word.
- `src/ui/complete.rs:30-33,461` — every call tokenizes the whole text up to the cursor, and `in_line_comment` tokenizes it a second time. This runs on the UI thread on every keystroke (P-16). The 2 ms test uses only a short text. This is fine for normal scripts; keep it in mind if very large scripts become a use case.

VERDICT: accept
KANBAN-DONE P-15
