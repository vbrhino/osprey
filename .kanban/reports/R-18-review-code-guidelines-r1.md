# R-18 review — code-guidelines (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean.

Findings (all minor, comment hygiene; no defects):
- src/ui/app.rs (`with_worker` doc) — rewrapped badly: "...for its profile's engine. Its tabs and providers are the ones the store saved; none of its connections" runs far past 100 cols and the paragraph is lopsided — rewrap.
- src/engine/mod.rs (caps test comment) — "Elasticsearch answering true for Explain ... a false cap on SQL" line is >100 cols; rewrap.
- src/engine/mod.rs (`Kind::check_read_only` doc) — "Ok when every statement / command / request of `script` only reads (the run gate's classifier)." is >100 cols; shorten.
- src/ui/profiles.rs (new ES test comment) — first line >100 cols; rewrap.
- src/ui/editor.rs `set_engine` is `pub(crate)` while neighbouring methods are `pub`; consistency only.

No dead code, no `#[allow]`, no needless clones; `match` used over `if let` chains; `validate_address` extracted rather than duplicated.

VERDICT: accept
KANBAN-DONE R-18
