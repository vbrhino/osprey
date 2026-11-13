# Y-08 review: code-guidelines (r1)

Ran: `cargo fmt --check` ok, `clippy --all-targets -D warnings` clean, `cargo test -q`: 1541 pass, 1 fail
(`ui::app::tests::test_connection::the_button_is_off_while_a_test_runs`, Redis connection-test counter 2 vs 1; Redis code, not touched by this diff).

## Findings

- src/ui/grid.rs:`show_match` — `all` (Vec + `format!` per line + join) is built every frame for every visible row, though `on_hover_text` needs it only on hover. Hot path allocation. Use `on_hover_ui` (lazy) instead.
- src/ui/grid.rs:`show_grid` row loop — `match_lines(cell)` runs twice per visible row per frame (`matched_columns` and `show_match`), each allocating a `String` + `Vec` per line. Minor; parse once per row if it shows in profiling.
- src/ui/grid.rs:`tsv_lines` — `.map(without_markers)` allocates a new `String` per line even when no marker is present. Minor; `Cow` or skip when no marker.
- src/es/reply.rs:`MatchLine` — `#[derive(Clone)]` unused by the diff. Minor, drop if not needed.

No `#[allow]`, no dead code, no clone-where-borrow in the new logic. `match` used appropriately.

VERDICT: accept

KANBAN-DONE Y-08
