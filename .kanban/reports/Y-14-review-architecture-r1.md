# Y-14 review — architecture, round 1

Diff: `git diff build...HEAD` — src/ui/app/transfer.rs, src/ui/app/tests/transfer.rs only. fmt and clippy (-D warnings, all targets) clean.

- Scope holds: no other module, Cargo.toml, lib.rs or mod.rs touched; architecture.md names no signature for `Dialog`.
- Threading rules untouched: dialogs still run on the UI thread, no new channels.
- Boxed closures (not generics/traits) is the minimal seam; `App` stays non-generic. No over-engineering.
- No `static` remains in tests/transfer.rs.

Findings:
- src/ui/app/transfer.rs:29-37 — `save_file` uses the `SaveFile` alias but `open_file` spells its type inline — inconsistent; nit, taste only.
- src/ui/app/plan_file.rs:24-26, src/ui/app/export.rs:68 — still `fn` pointers, so tests there need statics to carry state. Out of Y-14 scope; at most a follow-up card.

VERDICT: accept
KANBAN-DONE Y-14
