# N-05 — implement report (r1)

## Changed

- `src/sql/readonly.rs` (only file, +620): `Refused`, `check_read_only` exactly as in
  `.kanban/architecture.md`, plus private `check_batch`, `is_denied`, `starts_statement`, `check_proc`,
  `check_set`, `check_isolation`, `is_word`, `is_punct`, `refuse_at`, `not_allowed` and consts
  `INFO_PROCS` (16), `DENIED_WORDS` (43, verified word-for-word against the brief), `SET_OPTIONS` (20),
  `STATEMENT_STARTS`. 24 tests in `#[cfg(test)] mod tests`.

Rules implemented in order per batch: deny list on every `Word` (plus any word starting `xp_`) →
statement start (batch start and after each `;`, runs of `;` skipped) → `NEXT`+`VALUE` → `EXEC`/`EXECUTE`
operand (proc, optionally `sys.`+proc) → `SET` operand (variable, allowed option, or
`TRANSACTION ISOLATION LEVEL` limited to `READ UNCOMMITTED` / `READ COMMITTED` / `SNAPSHOT`).
Deny list is checked before the statement-start rule, so `SELECT 1; DROP TABLE t` names `DROP`.
No `to_uppercase`, only `eq_ignore_ascii_case`; no new dependency, no `unwrap`/`expect` outside tests.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` (no warnings), lib `136 passed; 0 failed; 2 ignored` (the 2 are the live
tests), integration/doc tests ok. Also mutation-checked — removing one rule fails exactly its test:
NEXT rule → `sequence_values_are_refused`; SET rule → `set_options_outside_the_list_are_refused` +
`isolation_level_is_limited`; start rule → `unknown_statement_starts_are_refused`; EXEC rule →
`exec_must_name_an_allowed_info_proc`; isolation levels → `isolation_level_is_limited`.

Committed on this branch: `7238377 N-05: read-only gate refuses any statement that could write`.

## Notes / open points for review

- Reason texts: the brief fixes four. For an `EXEC`/`SET` operand that is not a word, the refusal names
  that token (`EXEC('…')` → `( is not allowed`, `EXEC @p` → `@p is not allowed`); when the script ends
  right after `EXEC`/`SET`, it names that word (`EXEC is not allowed`). No fifth message was added.
- A batch that is only whitespace or a comment passes (there is nothing to send); only a script with no
  batches at all is `empty script`.
- The deny list refuses its words anywhere, so a column literally named `send`/`save`/`into` is refused —
  accepted cost of failing closed.
- Statement starts are only visible at batch start and after `;`; inside a batch without `;` rules 2–5
  carry the load, as the brief states. A parser would be needed for more (out of scope).
- Nothing wires the gate yet — that is N-08 (gate + rollback backstop).

KANBAN-DONE N-05
