# R-11 review — architecture (r2)

No commit since r1 (HEAD fc32bc3, worktree clean); the diff is unchanged. Both r1 defects remain:

- src/ui/conn_tree.rs:188 — still `if !link.kind().caps().catalog` to pick KeyTree vs Explorer. Unfixed: a cap stands in for an engine-specific UI choice; Elasticsearch would get the KeyTree.
- src/ui/app/run.rs:338, src/ui/app/connection.rs:241 — still `Kind::Redis => kv, _ => sql`. Unfixed: wildcard sends SQL commands for any other engine; no compiler help for a third engine.

The r1 no-action notes stand.

VERDICT: rework

KANBAN-DONE R-11
