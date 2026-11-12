# F-17 review — code-guidelines (round 1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean. No `#[allow]`.

## Findings

- src/sql/params.rs:91-98 — `binds[&(position + 1)]` panics (HashMap `Index`) when the log has enough binds but not the positions, e.g. binds `[2]` and `[3]` for two `?`, or a duplicate/gap. The guard at :84 only compares counts. Pasted user text must not panic the UI thread; use `binds.get(..).ok_or_else(|| format!("no bind for parameter {}", position + 1))?`.
- src/sql/params.rs:222-224 — dead code: `DECLARE` already sets `in_declare = true` in the arm at :192, so this trailing `if` never changes anything. Delete.
- src/sql/params.rs:108 — span offsets computed via `as_ptr() as usize - sql.as_ptr() as usize` pointer arithmetic. Fragile (breaks if tokens ever stop borrowing from `sql`) and non-idiomatic. Track a running offset while iterating tokens, or add a `span` to `Token` in lex.rs.
- src/sql/params.rs:59-74 — five-arm `if let / else if` chain with a `continue` arm; clearer as a `match` on a small line-classification enum, or a `match` with guards. Taste-level, but it is the pattern the brief names.
- src/sql/params.rs:28 — `found.key.clone()` per placeholder only to feed the `HashSet`; `seen: HashSet<&str>` borrowing from a collected `Vec` avoids the allocation. Minor.
- src/sql/params.rs:194-211 / 16-19 — the keyword lists (`PROC/PROCEDURE/FUNCTION`, `STATEMENT_WORDS` membership) are re-scanned with `eq_ignore_ascii_case` in two places (`starts_arguments`, `declared_variables`); a small `is_statement_word(&str)` helper removes the duplication.

VERDICT: rework

KANBAN-DONE F-17
