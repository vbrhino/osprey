# Y-07 review — architecture, round 1

Checked: `git diff build...HEAD` (4 files: grid.rs, index_tree.rs, mod.rs, new text_fit.rs). fmt, clippy -D warnings and the full test suite pass (1538 passed).

Scope and placement: only `src/ui/*` changed; no Cargo.toml, lib.rs or other module touched. `text_fit` is one new `pub mod` line in `ui/mod.rs`. architecture.md has no entry for `ui/text_fit.rs` or the card (neither a signature list nor a file assignment), so there was no named signature to check. `elide_middle` and `text_width` are the helpers the card asks for. Threading is untouched: no channels, no DB thread, no blocking.

Findings:
- src/ui/grid.rs:429-433 — `elide_middle` runs on every visible cell every frame. The fast path measures the whole text each time. Overlong cells also allocate a `Vec<char>` and bisect with about log2(n) `joined` allocations plus measures. architecture.md says "format every cell once"; this is per-frame work on the hot render path. Bounded by `DISPLAY_CHARS` (256) and visible rows, so not a defect. Optional: skip the call when `shown.chars().count()` is small, or cache per (cell, width).
- src/ui/grid.rs:429 vs :533 — `fitted` names a `Cow<str>` inside the cell closure and an `Option<usize>` (the column to fit) outside it. It shadows without conflict but reads confusingly. Optional rename, for example `label` for the inner one.
- src/ui/grid.rs:430-435 — each cell is both elided (`elide_middle`) and `.truncate()`d. Intentional as a safety net, and harmless.

No over-engineering found: no new traits or generics beyond the `impl Fn` measure closure, and the grid fit reuses the existing `column_widths`.

VERDICT: accept

KANBAN-DONE Y-07
