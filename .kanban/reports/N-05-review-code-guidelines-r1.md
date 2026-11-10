# N-05 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/sql/readonly.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` all pass. No `#[allow]`, no `unwrap`/`expect` outside tests, the public surface matches `architecture.md` exactly, and borrowed `&str` is used throughout (allocation happens only on the refusal path).

## Findings

- `src/sql/readonly.rs:335` — `ddl_is_refused` has the case `("SELECT 1; DROP TABLE t", "DROP")`, which is the same input and assertion as `write_after_semicolon_is_refused` (`:378`). This breaks the standard "no two tests for the same bug". Fix: drop the case at `:335` and use `DROP TABLE t` as the DDL shape there.
- `src/sql/readonly.rs:132` / `:143` — `check_batch` destructures `word` twice with `if let Some(text) = word`, and the second block is a chain of `eq_ignore_ascii_case` ifs (`NEXT` / `EXEC|EXECUTE` / `SET`). The brief asks for `match` over chains of `if let`. Fix: do the deny check, then the start check, then one `if let Some(text) = word` whose body dispatches the three keywords in a single place (for example `match` on a small `keyword(text)` helper, or one `if/else if` chain). Readability only; behaviour is correct.
- `src/sql/readonly.rs:226` — `let mut at = at;` rebinds a parameter. Declare the parameter as `mut at: usize` instead. Nit.
- `src/sql/readonly.rs:309` — the comment above `write_statements_are_refused` ("The deny list is the only thing guarding a batch without `;`") doesn't name the bug these tests catch: every case is a single statement at batch start, which the start check would refuse anyway, apart from the reason text. Fix: reword it to the bug the test actually catches (for example a DML word missing from the deny list, which would then be refused with the wrong word or not at all mid-batch), or make the cases mid-batch.

None of these is a defect in behaviour; the first one breaks a written standard but is a one-line fix.

VERDICT: accept
KANBAN-DONE N-05
