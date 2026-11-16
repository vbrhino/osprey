# Y-28 review — code-guidelines r1

fmt, clippy `-D warnings`, `cargo test -q`: clean. No `#[allow]`, no dead code found.

Findings (minor, taste-level):
- src/ui/palette.rs `marked`/`hit_label`/`row_label` — `text: String` is built with `format!`, then re-formatted with `format!(" {text}")` in `marked`: two allocations per row per frame while the palette is open. Take `&str`/`impl Display` parts and append the pieces to the job directly (`job.append(" ", ..)`, then the name). Not a hot-path defect at LIMIT=20.
- src/ui/explorer.rs `light_revealed_kind` — allocates `(database.to_owned(), schema.to_owned())` every frame for the whole 2 s lit period (it is called while `is_schema` holds, not only until `scrolled`). Gate on `!wish.scrolled` (also lets the user switch the chip off after the row is found) or use an entry lookup that avoids the clone on the hit path.
- src/ui/explorer.rs `show_schema` — same: `open_branch` runs every frame during the light, so the user cannot collapse the schema for 2 s; `reveals_group`/`forced` stop at `scrolled`, this one does not. Inconsistent; gate on `!scrolled`.
- src/ui/app/tests/tree.rs `TABLES` — sixty hand-typed names plus `(0..60).map(|at| TABLES[at])`; `TABLES.iter()` removes the index, and `named(60, "t")`-style generation would remove the table.

VERDICT: accept
KANBAN-DONE Y-28
