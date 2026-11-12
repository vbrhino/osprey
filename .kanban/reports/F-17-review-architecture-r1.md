# F-17 review — architecture, round 1

Checked: `git diff build...HEAD` (7 files), fmt/clippy/test all green (1395 pass).
`architecture.md` lists no public signatures for F-17 (only the prose at "Editor and grid helpers"), so none to match.

Findings:
- src/ui/app.rs:840 — `Explain` still calls `self.explain(sql, actual)` with the raw text, so a script with `?`/`:name`/undeclared `@name` is explained unfilled — minor; not named by the acceptance criteria, so not a defect here.
- src/ui/app/params.rs:~85 — `param_memory` is cleared wholesale at 100 entries instead of evicting the oldest, although the doc comment says "the oldest memory goes" — doc/behaviour mismatch, low impact.
- src/ui/editor.rs:55 — `PASTE_WITH_BINDS` is `pub(crate)` and duplicates `BINDS_TITLE` in `app/params.rs` ("Paste with binds") — two constants for one label; keep one.

Layering holds: lexing/binding is pure in `sql/params.rs`; UI windows are in `ui/app/params.rs`; `bind` output goes through `self.run`, so the gate sees the final text. No threading change, no new traits/generics, no touched modules beyond `sql/mod.rs`, `app.rs`, `editor.rs` registration.

VERDICT: accept
KANBAN-DONE F-17
