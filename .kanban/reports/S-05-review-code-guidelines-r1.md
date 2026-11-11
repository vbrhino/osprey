# S-05 review — code-guidelines (r1)

fmt, clippy -D warnings, tests: all clean. No `#[allow]`, no dead code.

Findings (minor, non-blocking):
- src/ui/health_widget.rs:25-37 — per-frame allocations: `"?".to_owned()`, `headline.clone()`, a second `"Server health unknown".to_owned()`; `text` can be `&str` (`"?"` / `&health.headline`), the label only needs `String` in the `Some` arm (e.g. `Cow<'static, str>`). Runs every frame in the connection bar.
- src/ui/health_widget.rs:41 — `label.clone()` inside `widget_info` closure; closure is `Fn`, clone is needed only because `label` is reused; with `Cow`/borrowed label still one clone. Low value; fine to leave.
- src/ui/health_widget.rs:46-50 — popup `ui.horizontal` + manual dot is fine; no issue.

No defects against the facet.

VERDICT: accept
KANBAN-DONE S-05
