# N-04 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (935060f, `src/sql/lex.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green. No `#[allow]`, no clones, no `String` allocation; tokens borrow from input.

Findings (all minor, none blocks):

- `src/sql/lex.rs:306` — test comment says "dotted names stay whole", but the test has no dotted name (`a$b`); dotted names are split into `Word . Word` (see `:395`). A misleading comment in a security-gate test invites a wrong reading of the lexer's contract. Reword to "`$` names stay whole".
- `src/sql/lex.rs:186-191` — `bump`'s `None => end` arm cannot run: both callers (`:138`, `:143`, `:145`) call it only after `peek()` returned `Some`. Dead branch; the doc's "or `end` at the end of input" describes a case that never occurs. Either drop the fallback or (simpler) fold peek+bump into one `eat_if(chars, pred) -> Option<usize>` helper.
- `src/sql/lex.rs:75-115` — every arm but the two comment arms wraps the same `Ok(Some((kind, end)))`; the `?` sits inside the tuple. Returning `Result<Option<TokenKind>, _>`-plus-end from a small inner match, or letting comment arms `return Ok(None)` and wrapping the rest once, removes the 8× repeated shape. Readability only.

VERDICT: accept

KANBAN-DONE N-04
