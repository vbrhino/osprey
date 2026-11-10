# N-18 — History panel: query log of the current database

You implement card N-18 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-18-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/history.rs` exactly as in `.kanban/architecture.md`.

## Constraints
- `preview` and `relative_time` are pure and tested; `show` is drawing code.
- Rows in an `egui::ScrollArea::vertical()`; previews computed in `set_entries` once (keep them next to the
  entries), not per frame.
- Date formatting with `chrono` (`DateTime::from_timestamp_millis`).

## Pointers
- `src/store/history.rs` (`HistoryEntry`).

## Boundaries
Only `src/ui/history.rs`.

## Acceptance criteria
- [ ] `preview` collapses whitespace runs (newlines included) to one space, trims, and cuts at `max_chars` characters (not bytes) with `…`
- [ ] `relative_time`: < 1 min `just now`, < 1 h `N min ago`, < 24 h `N h ago`, < 7 d `N d ago`, else `YYYY-MM-DD` (UTC); a future time reads `just now`
- [ ] a filter box on top; editing it returns `FilterChanged` (the app reloads with `filter()`)
- [ ] each row: `★`/`☆` toggle (→ `SetFavorite`), the preview (hover: full SQL), run count and relative time; click → `Load(sql)`, double-click → `Run(sql)`, context menu `Delete` → `Delete(id)`
- [ ] an empty list says `No queries yet on this database`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# N-18 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/history.rs` (`ui/mod.rs` already had `pub mod history`). Public items match `architecture.md` exactly (`HistoryAction`, `HistoryPanel::{new, filter, set_entries, show}`, `preview`, `relative_time`); extra `Default` impl is the clippy `new_without_default` companion, not new surface. No store call, no channel, no blocking work in `show`; previews are computed once in `set_entries`, not per frame. `chrono`/`egui` already in `Cargo.toml`. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (197 passed).

## Findings

- `src/ui/history.rs:14-18,128` — star glyphs inverted: a starred entry shows `☆` (hollow), an unstarred one `★` (filled). `architecture.md` "Window layout" draws the favorite history row as `★ SELECT …`, and `ui/explorer.rs:463-466` marks starred objects with `★`. The user sees favorites as the hollow ones, opposite to the explorer panel next to it. Fix: favorite → `★`, not favorite → `☆` (rename constants to what they show, e.g. `STARRED`/`UNSTARRED`).





### code-guidelines
# N-18 — review code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/history.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` pass. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/history.rs:136` (`show_row`) — `.on_hover_text(&row.entry.sql)` copies the full SQL of every row on every frame: in egui 0.37 `on_hover_text` takes `impl Into<WidgetText>` and converts eagerly (`response.rs:785`, `&String` → `RichText::new(String)`) before checking hover. SQL length is unbounded (whole scripts land in the history), so a list of N entries allocates and copies N full scripts per repaint while nothing is hovered — exactly the "needless `String` allocation on a hot path" this facet rules out. Fix: `.on_hover_ui(|ui| { ui.label(&row.entry.sql); })`, which only builds the text while the row is hovered. (Optional: keep the accessible description via `describe_for_accessibility` with the preview, not the full SQL.)
- `src/ui/history.rs:23` — the `///` "A minute, an hour, a day and a week in milliseconds." attaches to `MINUTE_MS` only; `HOUR_MS`, `DAY_MS`, `WEEK_MS` have none. Use a plain `//` group comment or one doc line each. Nit.
- `src/ui/history.rs:60-115` — `new()` plus a hand-written `Default` that calls it; both fields are `Default`, so `#[derive(Default)]` on `HistoryPanel` (and `new` → `Self::default()`, or drop `new`) is the idiomatic, shorter form. Nit.
- `src/ui/history.rs:158` (`preview`) — `split_whitespace().collect::<Vec<_>>().join(" ")` builds a `Vec` and an intermediate `String` before the `chars().take()` copy. Not a hot path (runs once per entry in `set_entries`), so no action required; noted only because a single pass pushing into one `String` with a char counter would do it without the two throwaway allocations.



