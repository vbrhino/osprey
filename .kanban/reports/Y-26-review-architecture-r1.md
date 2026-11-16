# Y-26 review — architecture (r1)

Checked: `git diff build...HEAD` (src/ui/conn_tree.rs, src/ui/explorer.rs only; no Cargo.toml/lib.rs/mod.rs change). fmt, clippy -D warnings, tests all green. architecture.md names only "Sticky path (top of the panel)" for this card and lists no signatures; nothing contradicts it. No threading/channel impact (pure UI, no blocking). Bar is painted via `ui.painter()` over the scroll area, no layout change.

Findings (all minor, none block):
- src/ui/conn_tree.rs:~239 (`struct ScrolledTo(Option<Rect>)`) — wrapper holds an `Option` that is only ever `Some`, plus a `Default` derive and a second doc comment duplicating the `SCROLLED_TO` const doc. Store `egui::Rect` directly in temp data; drops one type and the `if let Some(ScrolledTo(Some(..)))` nesting.
- src/ui/conn_tree.rs:~121 — click target rect is stored from the click frame and applied next frame; if the panel scrolls/relayouts in between the rect is stale. Acceptable for a one-frame hop; note only.
- src/ui/conn_tree.rs (test `the_pinned_path_names_the_headers_above_the_rows_on_screen`) — assert message literal contains a run of spaces ("first one that              scrolled") from a mangled line continuation. Cosmetic.

VERDICT: accept
KANBAN-DONE Y-26
