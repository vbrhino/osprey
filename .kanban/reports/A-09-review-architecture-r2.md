# A-09 review — architecture facet, round 2

Checked: `git diff build...HEAD` (14 files; no Cargo.toml/lib.rs/mod.rs changes). fmt, clippy `-D warnings`, `cargo test -q`: clean.

## Round 1 findings
1. Prune failure in `store_error` — fixed: `src/ui/app.rs:405-406` prunes in `start` and ignores the result; `store_error` is untouched.
2. Retention writes per drag step — fixed: `src/ui/settings.rs:101` commits on `drag_stopped()`/`lost_focus()`.
3–5. Minor/doc items; no action needed in this facet.

## New findings
None. Threading unchanged (no new threads or channels), no extra abstractions.

VERDICT: accept

KANBAN-DONE A-09
