# F-20 implement — round 3

## Changed
- `src/ui/editor.rs`: `#[cfg(test)] pub(crate) fn revealing()` — exposes the pending reveal target to tests (outside the listed boundaries; the reviewer asked for exactly this accessor, test-only, no runtime surface).
- `src/ui/app/tests/catalog.rs`: `opening_a_hit_asks_for_its_definition_and_stops_the_search` now asserts the editor's reveal target is the match's character index (text `SELECT 'é needle'` → 10, not byte 11), tying `show_definition`'s `reveal` call to the hit.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1201 lib tests pass, rest ok).

## Open
Non-blocking items from the review left as is: profile-id mismatch, "no database at all", multi-db live check, Cancel button click.

KANBAN-DONE F-20
