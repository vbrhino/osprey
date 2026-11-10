# N-18 — review code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/history.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` pass. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/history.rs:136` (`show_row`) — `.on_hover_text(&row.entry.sql)` copies the full SQL of every row on every frame: in egui 0.37 `on_hover_text` takes `impl Into<WidgetText>` and converts eagerly (`response.rs:785`, `&String` → `RichText::new(String)`) before checking hover. SQL length is unbounded (whole scripts land in the history), so a list of N entries allocates and copies N full scripts per repaint while nothing is hovered — exactly the "needless `String` allocation on a hot path" this facet rules out. Fix: `.on_hover_ui(|ui| { ui.label(&row.entry.sql); })`, which only builds the text while the row is hovered. (Optional: keep the accessible description via `describe_for_accessibility` with the preview, not the full SQL.)
- `src/ui/history.rs:23` — the `///` "A minute, an hour, a day and a week in milliseconds." attaches to `MINUTE_MS` only; `HOUR_MS`, `DAY_MS`, `WEEK_MS` have none. Use a plain `//` group comment or one doc line each. Nit.
- `src/ui/history.rs:60-115` — `new()` plus a hand-written `Default` that calls it; both fields are `Default`, so `#[derive(Default)]` on `HistoryPanel` (and `new` → `Self::default()`, or drop `new`) is the idiomatic, shorter form. Nit.
- `src/ui/history.rs:158` (`preview`) — `split_whitespace().collect::<Vec<_>>().join(" ")` builds a `Vec` and an intermediate `String` before the `chars().take()` copy. Not a hot path (runs once per entry in `set_entries`), so no action required; noted only because a single pass pushing into one `String` with a char counter would do it without the two throwaway allocations.

VERDICT: rework
KANBAN-DONE N-18
