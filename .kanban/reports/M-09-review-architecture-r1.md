# M-09 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/grid.rs`. Both signatures match `architecture.md` exactly. No new dependency, no `Cargo.toml`/`lib.rs`/`mod.rs` change, no threading or channel code. Body uses `TableBuilder … body(|b| b.rows(h, n, …))`, so only visible rows are laid out; widths come from the caller, not computed per frame. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (20 passed) all clean.

Findings (non-blocking):

- `src/ui/grid.rs:9,56` — `show_grid` hard-codes `at_least(MIN_COLUMN_WIDTH = 32.0)` while `column_widths` takes the caller's `min`. A caller passing `min < 32` gets a different floor in the grid than in the computed widths. Two sources of truth for the same bound; harmless today, confusing when M-13 picks its `min`. Optional: document the 32 px floor, or drop `at_least` on data columns and rely on the passed widths.
- `src/ui/grid.rs:76` — `format!("{}", row_index + 1)` allocates a `String` per visible row per frame. Bounded by visible rows (~tens), so not a hot-path violation; noting it only against the "UI never formats" spirit. `ui.weak((row_index + 1).to_string())` is the same cost; acceptable as is.

No over-engineering: no traits, generics or extra abstractions; three private consts only.

VERDICT: accept
KANBAN-DONE M-09
