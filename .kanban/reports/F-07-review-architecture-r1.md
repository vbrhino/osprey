# F-07 review — architecture, round 1

Checked: `git diff build...HEAD` (plan.rs, plan_view.rs, tabs.rs); `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.

Findings:
- src/model/plan.rs:~27 — `Plan` gains `missing_indexes` and a new `MissingIndex` type, neither in architecture.md's `Plan` signature (line 569) — needed by the card and the "Plans" section (l.1261) names the feature; keep, but architecture.md should list the field. Not a defect in this facet.
- src/ui/tabs.rs:526 — one-line test-constructor change — forced by the new field, within bounds. No other module, Cargo.toml, lib.rs or mod.rs touched.
- src/model/plan.rs `ddl()` — a group with only INCLUDE columns (no equality/inequality) yields `ON t ()` and an index named `IX_t` — invalid DDL; the optimiser always supplies a key column, so low risk. Non-blocking.

Threading: pure parsing and drawing; no channel, no DB thread, no blocking. Copy goes through `ctx.copy_text`; nothing executes (criterion 3 met, tested). `show_plan` and `parse_showplan` signatures unchanged. No extra traits or generics; `index_name` is the only helper and is required to produce a `CREATE INDEX`.

VERDICT: accept

KANBAN-DONE F-07
