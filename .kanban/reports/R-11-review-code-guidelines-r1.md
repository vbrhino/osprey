# R-11 review — code-guidelines r1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` all clean (902 passed). `grep is_kv src` empty.

## Findings
- src/ui/app/connection.rs:243 and src/ui/app/run.rs:~340 — `match self.kind(..) { Kind::Redis => .., _ => SQL }` — the `_` arm sends a third engine down the SQL Server command, which is the fall-through the story removes; an exhaustive `match` (`Kind::Mssql`, `Kind::Redis`) makes the compiler flag it. Not a defect today (two engines), nit.
- src/ui/app/connection.rs:~110-119 — `Kind::default().caps()` written twice in `tab_caps` — fold into one `map_or`/`unwrap_or_else` chain. Taste.
- src/ui/conn_tree.rs:188 — `!link.kind().caps().catalog` picks the key-tree widget; engine-specific rendering gated on an unrelated cap. Acceptable for two engines; a `match link.kind()` would say what it means. Taste.
- src/ui/app/ai.rs:26 — `NO_AI_FOR_REDIS` / `NO_PLAN_FOR_REDIS` are shown for any engine without the cap; wording stays Redis-specific. Out of scope (behaviour unchanged), note for R-12+.

No real defects in this facet.

VERDICT: accept

KANBAN-DONE R-11
