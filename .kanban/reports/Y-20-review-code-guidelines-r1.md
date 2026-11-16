# Y-20 review: code-guidelines, round 1

fmt, clippy `-D warnings` and `cargo test -q` all pass. No `#[allow]`, no dead code.

Findings (non-blocking):
- src/ui/explorer.rs:`labelled` — six parameters, two adjacent `bool`s (`starred`, `strong`); call sites read `false, false`. Two bools in a row are easy to swap. Taste: an enum or small struct would read better. Not a defect.
- src/ui/explorer.rs:`name_of` — `pub` in the library but only tests and `examples/perf_frames.rs` call it. It allocates up to 7 Strings per call (`to_owned` plus one `replace` per mark). Fine off the hot path; every caller is test or example.

VERDICT: accept
KANBAN-DONE Y-20
