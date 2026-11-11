# F-27 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy `-D warnings`, `cargo test -q` all clean (1213 pass).

Scope/boundaries: changes stay in `src/es/` (mod.rs, new profile.rs, reply.rs) and `src/ui/app*` (app.rs field, run.rs, view.rs, tests/es.rs). No Cargo.toml/lib.rs change. No UI blocking, no new channel/thread; the toggle only rewrites the script string before `backend.execute`, DB thread untouched. Editor text and history keep the typed script (tested).

Findings:
- src/es/profile.rs:15 — `pub fn with_profile` is a public item not listed in architecture.md (the file is not named there at all; `es/mod.rs` line in the module tree not updated) — brief says no public items beyond the listed ones — low; only `run.rs` uses it, so `pub(crate)` would match the file's other helpers. Not a defect in behaviour.
- src/es/profile.rs:63 — `method_name` re-implements the console method words next to `console::method_of`; the two can drift when a method is added — low, taste.
- src/es/profile.rs:15-30 — `with_profile` re-emits the script from parsed requests, so comments and a triple-quoted body that does not parse as JSON are handled by "keep as written" (no profile, message shown) — acceptable, noted only.

No finding blocks the facet: threading rules hold, no extra traits/generics, signatures minimal.

VERDICT: accept

KANBAN-DONE F-27
