# R-11 review — architecture (r3)

Still no commit since r1/r2 (HEAD fc32bc3, worktree clean, diff unchanged). Both defects remain:

- src/ui/conn_tree.rs:188 — `if !link.kind().caps().catalog` still picks KeyTree vs Explorer. Unfixed.
- src/ui/app/run.rs:338, src/ui/app/connection.rs:241 — `Kind::Redis => kv, _ => sql` wildcard still sends SQL commands for any other engine. Unfixed.

VERDICT: rework

KANBAN-DONE R-11
