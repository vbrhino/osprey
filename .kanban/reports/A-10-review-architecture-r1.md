# A-10 review — architecture, round 1

Checked: `git diff build...HEAD` (2 files: `src/es/protocol.rs`, `src/ui/profiles.rs`); fmt, clippy `-D warnings`, `cargo test -q` all green (1053 passed).

Findings:
- src/es/protocol.rs:75 — `without_userinfo` re-implements the authority/userinfo parsing of `split_userinfo` (src/ui/profiles.rs:350) — two copies of the same rule in two modules; they can drift. Minor: the worker-side strip is a deliberate defence for profiles stored before this change and is the only way to guarantee `server_name` has no `@`; acceptable, not a defect.
- src/ui/profiles.rs:226 — `validate` runs before the split, so `http://u:p@` (empty hostname) passes and saves host `http://`. Edge case, outside the stated criteria; not a defect for this facet.

Scope: only files the architecture map assigns (`es/protocol.rs` R-16, `ui/profiles.rs`); no signature, Cargo.toml, mod.rs or threading change. Split happens in the UI thread on Save (pure, non-blocking); password still flows through the existing `FormAction::Save` to the keychain path. No new traits/generics. Both acceptance tests present.

VERDICT: accept

KANBAN-DONE A-10
