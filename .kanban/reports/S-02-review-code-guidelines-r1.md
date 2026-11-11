# S-02 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all clean.

Findings:
- src/ui/filter_bar.rs:109 — `icon_label(ui, MAGNIFYING_GLASS, "")` gives the icon an empty accessible name and empty hover text; the sibling `FUNNEL` uses "Filter". Name it (e.g. "Search") — minor.
- src/ui/filter_bar.rs:~230 — `let mut search = search;` rebinding; declare the parameter `mut search` instead — style only.

No defects: borrows used (`Option<&mut String>`, `as_deref_mut`), no clones, no `#[allow]`, no dead code.

VERDICT: accept
KANBAN-DONE S-02
