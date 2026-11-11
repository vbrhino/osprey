# R-24 implement r1
- Changed `src/es/readonly.rs`: a first segment `_all` is skipped when locating the endpoint; added test `a_leading_all_is_an_index_name_not_an_endpoint`.
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
- Open: nothing.

KANBAN-DONE R-24
