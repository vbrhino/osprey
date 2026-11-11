# R-17 implement r1

## Changed
- `src/ui/index_tree.rs` (new): `IndexTree`, `IndexTreeAction` per architecture.md; flat row list drawn with `ScrollArea::show_rows`; filter box; per-index pending tracking; failures shown, re-requested on next expand; `request()` re-asks after a failed listing.
- `src/ui/mod.rs`: `pub mod index_tree;`

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (7 new tests).

## Open
- Alias vs index icon is decided by detail starting with "alias" (per the `alias → <index>` detail format).
- Expand/collapse takes effect on the frame after the click.

KANBAN-DONE R-17
