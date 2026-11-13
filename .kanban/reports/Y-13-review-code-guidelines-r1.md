# Y-13 review r1 — code-guidelines

fmt, clippy -D warnings, cargo test: green.

- src/es/reply.rs:434 — `write_value` re-implements marker stripping with a per-char filter; `model::result::unmarked` (Cow, borrows when clean) already exists. `out.push_str(&unmarked(text))` reuses it and keeps the clean-string case a single memcpy on the per-cell hot path. Minor.
- src/es/reply.rs:23-25 — `asks_marks` allocates a `format!` string and a lowercased copy of the whole body per request. Cold path; a const escape (`"\\ue000"`) would drop the format. Taste, not a defect.

No dead code, no `#[allow]`, constants used throughout (no stray `\u{1}`/`\u{2}` left in src/tests).

VERDICT: accept

KANBAN-DONE Y-13
