# A-19 review — architecture (r1)

Checked: `git diff build...HEAD` (4 files); `cargo fmt --check`, clippy `-D warnings`, `cargo test -q` all pass.

Findings:
- src/model/export.rs:84 — `export_with` + `ExportOptions` extend the fixed `export` signature in architecture.md (the signature already drifted by `order`); `export` kept as thin wrapper so copy paths (grid.rs:360, copy_as.rs:73, app/export.rs:188) stay untouched — sound, no change needed. architecture.md interface block is not updated (doc only, not blocking).
- src/ui/app.rs, src/ui/app/export.rs — UI plumbing (export_options field, menu checkboxes) is beyond the model file, but required for the options to be reachable and covered by a test (tests/export.rs); no new module, no Cargo/lib/mod change. Threading respected: options cloned into the export thread, UI not blocked, no new channels.
- src/model/export.rs:101-143 — helper count (needs_guard, is_kind, is_binary, is_number, is_hex_literal, is_json_number) is modest and each is used; no trait/generic over-engineering. `is_binary` duplicates type-name knowledge outside `model::sort::value_kind` (minor taste, not a defect).

No actionable defects in this facet.

VERDICT: accept

KANBAN-DONE A-19
