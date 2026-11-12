# A-17 review — code-guidelines, round 1

fmt, clippy -D warnings, tests: clean. No `#[allow]`, no dead code (`shown_lines`, `SHOWN_LINES` removed).

- src/ui/run_gate.rs:99-107 `counts` — runs `split_batches(sql)` and allocates two Strings on every frame the dialog is open; the script is fixed once the dialog exists. Compute once in `ConfirmDialog::new` and store (or cache) — avoids per-frame parse of a long script.
- src/ui/run_gate.rs:110-117 `plural` — matches on the noun string (`(_, "batch")`) and returns `String`; stringly-typed special case, allocates. Simpler: `fn plural(n, one, many) -> &'static str`-style or inline `if n == 1`. Taste-level.
- src/ui/run_gate.rs:99 — card scope names "batch and statement counts"; `counts` shows lines and batches, no statement count. Functional facet should confirm; not a guideline defect.

VERDICT: accept
KANBAN-DONE A-17
