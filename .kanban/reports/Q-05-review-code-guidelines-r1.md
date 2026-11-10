# Q-05 review — code-guidelines (r1)

Checked: `git diff build...HEAD` (profiles.rs, connect.rs, app/tests/connection.rs); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]` added, no dead code found, `connect::validate` has no other callers than profiles.rs.

Findings (taste only, none blocking):
- src/ui/connect.rs `validate_index` — `NO_INDEX.to_owned()` twice; could be one `parse::<u8>().ok().filter(|i| *i <= LAST_DATABASE_INDEX).map(drop).ok_or_else(..)`. Style only.
- src/ui/profiles.rs `draw` — `database.get_or_insert_default()` followed by a per-frame `take().filter(..)` rewrites `cfg.database` every frame; works, but a `String` edit buffer would avoid the Option round-trip. Style only.

VERDICT: accept

KANBAN-DONE Q-05
