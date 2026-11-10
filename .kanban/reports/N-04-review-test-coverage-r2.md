# N-04 review — test-coverage, round 2

Method: read `git diff 935060f..HEAD` (the round-2 commit 9352c57, `src/sql/lex.rs` only). Then re-ran the round-1 mutations, plus new ones, on a scratch copy of `lex.rs`. Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q`.

## Round-1 findings: all closed

Every one of these mutations now fails at least one test:

| Mutation | Was | Now |
|---|---|---|
| decimal / hex scan eats alphanumerics (`1DELETE`, `0x1Fg`) | survived | caught |
| `--` or `'` honoured inside `/* */` | survived | caught |
| `/*` inside `--` (test added) | untested | caught |
| ASCII-only word start / ASCII-only digits after the first char | survived | caught |
| outer block comment left open, `'abc''`, `[a]]` | untested | caught |
| lowercase `n'…'`, leading-dot `.5`, signed exponent | survived | caught |
| `--` comment to end of input | untested | covered |

New mutations, all caught:

- nesting counter reset to 1
- doubled quote no longer stays inside the run
- hex branch disabled
- `#` dropped as a word start
- `@` dropped after the first char
- lone `\r` no longer ends a `--` comment

## Findings

None.

## Note (not this card)

One full run failed `db::catalog::tests::quote_ident_doubles_every_closing_bracket`. That test is not in this worktree's tree: `src/db/catalog.rs` is one line here and the test name does not occur. A re-run was clean: 103 passed, 2 ignored. The cause is most likely a stale or shared cargo build from another card's worktree (N-06). The diff for this card touches only `src/sql/lex.rs`.

VERDICT: accept
KANBAN-DONE N-04
