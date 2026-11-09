# M-06 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/db/protocol.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green (21 passed, 1 ignored).

## Findings (all minor, none blocking)

- `src/db/protocol.rs:105-110` — the `is_none()` check followed by `is_some_and` on the field just set is a two-step dance; `let first = *self.first_row_at.get_or_insert(now);` then `now.saturating_duration_since(first) >= self.max_age` says the same in one line and drops the always-true `Option` branch.
- `src/db/protocol.rs:114-118` and `:126-130` — identical "reset clock + `mem::replace` with a fresh `ResultSet`" block in `row_done` and `flush`; a private `fn take(&mut self) -> ResultSet` removes the duplication.
- `src/db/protocol.rs:78` — `columns` is kept twice (`self.columns` and inside `self.current`); `ResultSet::new(self.current.columns().to_vec())` would drop the field and the `clone()` in `new`. Taste; the current form is also clear.
- `src/db/protocol.rs:16-17` — doc of `Execute::sql` says "already split into batches" but the type is a single `String`; the field doc contradicts its type. Say what it is (the raw script; the DB thread splits it), or change the type when M-07 decides.
- `src/db/protocol.rs:9` — `Event` derives `Debug`, `Command` does not; tests/logging of commands on the DB thread (M-07) will want it. `ConnConfig` already derives `Debug`, so no secret-hiding reason applies.

No needless clones per row, no `String` allocation on the hot path (one `Vec<ColumnMeta>` clone per chunk is inherent to each chunk owning its columns), no `#[allow]`, no dead code.

VERDICT: accept
KANBAN-DONE M-06
