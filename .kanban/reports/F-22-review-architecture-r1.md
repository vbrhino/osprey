# F-22 review — architecture, round 1

Checked: `git diff build...HEAD` (7 files); `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` clean.
`.kanban/architecture.md` assigns no files or signatures to F-22, so judged against its layering and threading rules.

- src/ui/app/view.rs:636 — `load_details()` now runs on every table-tab render, not only the Details tab — one extra `TableDetails` read per opened table tab, even if the user never opens a cell menu. Guarded to once per tab, goes over the reading connection, never blocks the UI; acceptable and needed for the menu. Informational.
- src/ui/app/follow.rs:68 / :95 — `follows_of` rebuilds all entries (allocs, label strings) every frame and again on click — cheap (few keys per table), but a cache on the tab would be the alternative; not worth the extra state. Informational.
- src/ui/app/follow.rs:108-117 — filters are pushed into `query`, cloned, then re-assigned to the tab after `open_table`, because `open_table` reuses an existing tab and ignores the new query's filters. Correct (covered by `following_again_replaces_the_chips…`), but the clone/reassign is non-obvious; a one-line comment would help. Taste only.

Scope: only `ui/app/follow.rs` (new), the `mod` lines, `view.rs` wiring and `grid.rs` (`GridLink`, `GridView.links`, `GridAction::Follow`) change; no Cargo.toml/lib.rs/other module touched. Threading: no blocking, no new channels; the follow reuses `run_table_query` and the existing details command. No extra traits or generics; `Follows`/`Target` are the minimum for the grid-to-app handoff.

VERDICT: accept
KANBAN-DONE F-22
