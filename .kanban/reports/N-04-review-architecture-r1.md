# N-04 review — architecture, round 1

Checked:
- `git diff build...HEAD`: only `src/sql/lex.rs` (+430). The other commit only moves the card file. `Cargo.toml`, `lib.rs` and `sql/mod.rs` are unchanged.
- The public surface matches `.kanban/architecture.md:139-150` exactly: `TokenKind` (7 variants, `Clone, Copy, Debug, PartialEq, Eq`), `Token<'a> { kind, text: &'a str }`, `LexError` (3 `thiserror` variants, same messages) and `tokenize(&str) -> Result<Vec<Token<'_>>, LexError>`.
- All helpers are private free functions. There are no traits, generics beyond one `impl Fn` or extra types. It has no threading or channels and is pure code, so it does not touch the threading rules.
- `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` (12 lex tests) are all green.

Findings: none in this facet.

Outside this facet (raise in N-05 or the functional review, not a rework reason here):
- `src/sql/lex.rs:154`: a `--` comment ends only at `\n`. If SQL Server also ends a line comment at a lone `\r`, the gate and the server split the text differently, and a keyword could hide from the gate. Confirm how the server handles a lone `\r` and pin it in a test.

VERDICT: accept
KANBAN-DONE N-04
