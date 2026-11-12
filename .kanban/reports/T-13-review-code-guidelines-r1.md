# T-13 review: code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean. Vendor diff vs pristine tiberius-0.13.0 (registry copy) is 6 files, ~100 lines.

Findings (non-blocking):
- vendor/tiberius/src/tds/stream/query.rs:poll_next/`surfaces` — token→item predicate is written twice (poll_next match and `surfaces`); drift risk if one changes. Acceptable for a minimal patch.
- vendor/tiberius/src/tds/stream/query.rs:2 — new `use crate::tds::codec::{..}` placed after `tds::stream` import; rustfmt order differs (vendor not fmt-checked). Cosmetic.
- vendor/tiberius/src/tds/codec/token/token_info.rs — `Clone` derived on `TokenInfo`, unused in repo. Cosmetic.

No `#[allow]` added (two removed), no dead code in app code, worker.rs match arm exhaustive, live tests borrow/format sensibly.

VERDICT: accept
KANBAN-DONE T-13
