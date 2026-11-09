# M-02 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/sql/batch.rs` (the file `architecture.md` assigns to M-02). No `Cargo.toml`, `lib.rs` or `mod.rs` changes, no new dependency. `pub fn split_batches(script: &str) -> Vec<String>` matches the fixed signature exactly, doc comment included. The only other items are a private `State` enum and a private `Splitter`, with no traits, generics or extra public surface. Threading rules don't apply: this is a pure function with no I/O or shared state. `cargo fmt --check`, `clippy -D warnings` and `cargo test` all pass (9 tests).

Findings: none actionable in this facet.

Note, not a defect: a `GO` line with a trailing comment (`GO -- x`) does not split. SSMS does split on it. No acceptance criterion requires this and the fixed doc says "only token is `GO`", so the behaviour matches the contract.

VERDICT: accept
KANBAN-DONE M-02
