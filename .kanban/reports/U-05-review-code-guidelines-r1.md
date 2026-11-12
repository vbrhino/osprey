# U-05 review: code-guidelines (r1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]`, no dead code.

Findings (non-blocking):
- src/ui/editor.rs `lay_out` — two full-buffer copies per keystroke (`text.to_owned()` for `LaidOut.text`, `text.to_owned()` for `job.text`) — O(n) allocation on the hot path the card is about; the galley concat itself is also O(paragraphs). Fine for the 16 ms budget, but a shared `Arc<str>` would drop one copy.
- src/ui/editor.rs `lay_out` — ~100 lines, 7 params, three jobs (respan, per-line layout, concat) — split into helpers (`paragraph_layouts`, `concat_galley`) for readability.
- src/ui/editor.rs `lay_out` — `if kind == Kind::Mssql { .. } else { .. }` — `match kind` is the house form and survives a new `Kind`.
- src/ui/editor.rs `Edit::between` — `new_end` can fall inside a multi-byte char when the shared tail begins on continuation bytes (e.g. `é`→`©`); only compared against line starts, so harmless today, but undocumented.

VERDICT: accept

KANBAN-DONE U-05
