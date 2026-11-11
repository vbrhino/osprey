# R-24 review — architecture (r1)

Scope: `git diff build...HEAD` = 1 commit, only `src/es/readonly.rs`. No other module, Cargo.toml or signature touched. `check_read_only` signature unchanged. No threading/channel impact. fmt, clippy -D warnings, tests: pass.

Findings: none actionable.
- Fix is a 6-line local change (`index_end` skip of a leading `_all`); no new abstraction, trait or generic.
- Fail-closed kept: only the first segment is skipped, so `/_all/_all/_search`, `/_all/_bulk`, `/_all/_update_by_query`, `DELETE /_all`, `POST /_all` stay refused (covered by the table test).

VERDICT: accept

KANBAN-DONE R-24
