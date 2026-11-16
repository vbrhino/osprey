# Y-30 review — architecture, round 1

Checked `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass (1703 unit tests ok).

Findings:
- src/ui/grid.rs `show_grid` cell branch — the canonical/non-canonical split duplicates the `draw_cell_text(display_text(..))` call; `Cow` from `display` already borrows when canonical, so one path would do. Kept deliberately for the perf AC; low value, no action required.
- src/model/format.rs `ColumnType::parse` — lists non-MSSQL names (`half_float`, `scaled_float`, `unsigned_long`, `date_nanos`, `long`...) for ES. Not in the card scope; harmless, slight scope creep.
- src/ui/app/view.rs ~446 — no blank line between `show_text_size` and the new `show_grid_preferences` (and before the next doc comment); cosmetic, rustfmt does not enforce.
- src/ui/app/view.rs:337 `ensure_widths` resets widths on format change inside the sampler; correct, and the redraw needs no re-query (AC met).

Architecture conformance: new code only in `model/format.rs` (+`mod.rs`), `store/settings.rs` (Preferences fields as architecture.md lists), `export.rs` (`copy_tsv`), grid/view wiring. Export/INSERT/JSON keep the canonical path (`export_with` passes `CellFormat::default()`). No threading, channel or DB-thread change; the UI transform covers visible cells only, and `architecture.md` states the exception. No extra traits/generics. No defects found.

VERDICT: accept
KANBAN-DONE Y-30
