# U-05 review — architecture, round 1

Checked: `git diff build...HEAD` touches only `src/ui/editor.rs` and `examples/perf_frames.rs`; no signature, module, Cargo or threading change. fmt, clippy `-D warnings`, tests pass. perf_frames: editor_type_50k p95 3.08 ms (was 79), editor_type_5k 0.17, editor_scroll_50k 0.22 — all ok.

Findings (non-blocking):
- src/ui/editor.rs `lay_out` — one ~100-line function mixes span reuse, paragraph reuse and galley concatenation; splitting the paragraph loop into its own helper would ease review. Taste, not a defect.
- src/ui/editor.rs `lay_out` — each keystroke still copies the whole text twice (`LaidOut.text`, `job.text`) and `Edit::between` scans the buffer; O(n) memcpy, measured cheap at 50k lines. No action.
- src/ui/editor.rs `Edit::between` — `new_end` can fall inside a multibyte char (shared trailing byte); only used for comparisons, never slicing. Safe; no action.

Scope, abstraction level and threading: no over-engineering (Edit, Paragraph are private and each used); block-comment open/close test added.

VERDICT: accept
KANBAN-DONE U-05
