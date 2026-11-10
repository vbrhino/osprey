# P-17 — implement r1

## Changed

- `src/ui/palette.rs` (only file, 722 lines: ~290 code, ~430 tests)

Public surface exactly as `architecture.md`: `Palette::{new, open, show}`, `PaletteAction::{SelectTop, Definition, InsertName}`, `rank(query, catalog, limit)`. Plus `impl Default for Palette` (clippy `new_without_default`, same as `Editor`/`Explorer`).

Implementation notes:
- `rank` tiers `Exact < Prefix < WordStart < Substring` (private `Match` enum, derive order is the tier order), ties by `name.len()` then `schema`; stable sort keeps catalog order for full ties. Case-insensitive comparisons are allocation-free (`same`/`starts_with`/`contains` over lowercased `char` iterators); name parts are only built for the word-start tier.
- Word parts split at `_` and at camel boundaries, incl. acronyms (`HVType` → `HV`,`Type`); query words must start successive parts, in order (`ord li` → `order_lines`, `OrderLines`; `li ord` → nothing).
- Window: `egui::Window` anchored `CENTER_CENTER`, no title bar, `Order::Foreground`; search box `request_focus()` every frame it is open; keys are consumed before the box is drawn so Enter/Up/Down never reach the text.
- Enter order is CTRL → SHIFT → NONE: egui's `consume_key` uses `matches_logically`, so a `NONE` pattern also matches Shift+Enter.
- Enter on a procedure or function returns `Definition` (the AC only defines Enter for table/view; there is nothing to `SELECT TOP` from a procedure). Clicking a row acts like plain Enter.
- `InsertName` reuses `db::catalog::quote_ident`, so `]` in a name is doubled.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished dev profile` with no warnings; `cargo test -q` → 322 passed, 0 failed, 3 ignored (lib), 22 ignored (`tests/live.rs`, needs a server — not run), 2 passed (example). 17 of the lib tests are in `palette.rs`.

Committed on this branch: `374c4e4 P-17: quick object search (Ctrl+P) with ranked name matching`. Not pushed.

## Open

- Wiring (Ctrl+P key, catalog handoff, what each action does) is P-18; nothing calls `Palette` yet.
- Two judgement calls for the functional review: Enter on a procedure/function → `Definition`, and mouse clicks on rows. Both are tested.
- Kind icons are `▦ ▤ ▶ ƒ`; they are not in the bundled Ubuntu-Light subset and come from the system font provider eframe installs (same route as the `★` the explorer already draws).
- File is ~700 lines against the board's "~200 lines per card"; the code is ~290, the rest is the 17 tests.

KANBAN-DONE P-17
