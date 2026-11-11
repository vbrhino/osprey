# F-12 review — architecture, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings` clean; tests green.
Scope: 6 files, all within the card (new `model/copy_as.rs`, `mod.rs` one line, grid menu, App wiring, test). No Cargo.toml/lib.rs change. No threading change: copy runs on the UI thread, no channel or DB touch.

Findings:
- src/ui/app/export.rs:179-197 — `copy_set_as` repeats the tab/set/order/`COPY_MAX_ROWS` guard/`insert_table` block of `copy_set` (:153-175) — two copies of the clipboard-size rule drift apart. Minor; extract a shared prelude if touched again. Not blocking.
- src/model/copy_as.rs:63-69 — `exported` turns an `export` io error or UTF-8 failure into an empty string, and `copy_set_as` then copies "" silently; `copy_set` reports `copy_error`. Writing to a `Vec` cannot fail in practice, so low risk, but the error path is inconsistent with the sibling. Not blocking.
- src/model/copy_as.rs:34-36 — numeric type list is a local const, not shared with any existing type classification (`grid.rs`/filter code may have one). Check for duplication; no defect found.
- .kanban/architecture.md — has no `model/copy_as.rs` entry or `CopyAs`/`copy_as` signature, so "exact public signatures listed there" cannot be verified; the new public API (`CopyAs`, `ALL`, `label`, `copy_as`, `GridAction::CopyAs`) is unspecified, not contradicted. Overseer: add the signatures.
- No over-engineering: one enum, one pub fn, no traits/generics beyond `impl Iterator` helpers.

VERDICT: accept

KANBAN-DONE F-12
