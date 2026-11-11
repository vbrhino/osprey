# Q-19 review — architecture

Checked: `git diff build...HEAD` touches only `src/kv/mod.rs` (+`pub mod readonly;`) and `src/kv/readonly.rs`. Signature matches architecture.md:923 exactly; `Refused` reused from `sql::readonly`. No threading concerns (pure function). fmt, clippy `-D warnings` clean; 36 readonly tests pass.

Findings:
- src/kv/readonly.rs:~118 — refusal of a subcommand pair names only the parent (`CLIENT can change data…`, not `CLIENT KILL`) — cosmetic; card only requires naming the command. No action needed.

No actionable defects. No over-engineering: two const sorted slices, one function, sortedness test guards `binary_search`.

VERDICT: accept
KANBAN-DONE Q-19
