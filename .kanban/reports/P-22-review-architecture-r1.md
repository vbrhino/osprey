# P-22 review — architecture (r1)

Scope checked: `git diff build...HEAD` = only `src/store/tabs.rs`. fmt, clippy -D warnings, tests pass.

- Signatures match `architecture.md:510-513` exactly (`SavedTab{title,sql}`, `tabs()`, `save_tabs(&[SavedTab])`); `tabs` table schema (`position` PK) matches.
- No other module, Cargo.toml or mod.rs touched; no threading/channel concerns (UI-thread store call, per architecture).
- Transaction: `unchecked_transaction` is needed because `conn()` returns `&Connection`; DELETE + INSERTs 0..n commit atomically; drop-on-error rolls back. Empty list clears.
- No over-engineering: one private row mapper, no traits/generics.

Findings: none.

VERDICT: accept

KANBAN-DONE P-22
