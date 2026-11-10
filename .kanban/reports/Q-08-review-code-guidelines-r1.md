# Q-08 review — code-guidelines, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all clean. No `#[allow]`, no dead code.

Findings (taste-level, none blocking):
- src/sql/table_query.rs:~228 — `sql()` collects to `Vec<Option<String>>`, flattens, collects again. One pass: `.filter_map(|f| f.predicate().transpose()).collect::<Result<Vec<_>, _>>()?` — fewer allocations, less noise.
- src/sql/table_query.rs:~233,~236 — `sql.push_str(&format!(..))` allocates a temporary String; use `write!(sql, ..)` (`std::fmt::Write`) or push pieces.
- src/sql/table_query.rs:~96 `predicate` — the `if self.op == IsNull {"NULL"} else {"NOT NULL"}` re-tests the op after `operator()` already matched it; a single `match self.op` returning the full predicate would drop the `Option<&str>` indirection.
- src/sql/table_query.rs:~358 `null_filters_ignore_their_value` — also asserts the AtMost case (a valued operator); belongs in its own test or the name is misleading.

VERDICT: accept

KANBAN-DONE Q-08
