# U-01 review — code-guidelines

fmt, clippy -D warnings, tests: all clean. No `#[allow]`, no dead code, no needless clones.

Findings (non-blocking):
- src/ui/health_widget.rs:43-51 — pill size is forced by rewriting `TextStyle::Small` inside a scope, because `theme::pill` hardcodes `TextStyle::Small` (theme.rs:142). Works, but indirect; a font/style parameter on `pill` would state the intent. Taste, not a defect.
- src/ui/health_widget.rs:146 — closure named `height` returns a font size; rename `font_size`.
- src/db/health.rs:143-150 — `if cond {Warn} else {Ok}` on a multi-line condition; fine, but `is_none_or` call is the only one in the file — confirm MSRV supports it (build passes).

VERDICT: accept
KANBAN-DONE U-01
