# T-01 review — architecture, round 1

Diff: `git diff build...HEAD` = `src/ui/history.rs`, `tests/uat/sql.rs`. fmt, clippy `-D warnings` clean; new unit test passes.

- Scope: only `show_row` changed, no public signature, module, `Cargo.toml` or `lib.rs`/`mod.rs` touched. UAT scenario lives in `tests/uat/` (architecture.md:1033), `#[ignore]` as required.
- Threading: pure UI layout, no channel/DB involvement.
- No new abstractions, traits or generics.

Findings: none actionable.

VERDICT: accept
KANBAN-DONE T-01
