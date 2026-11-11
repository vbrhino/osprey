# F-20 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green. No `#[allow]`, no `unwrap`/`expect` outside tests, no Cargo.toml change.

## Findings

- src/ui/palette.rs:399 — `hit_label` re-implements the `ObjectKind` → "table"/"view"/"procedure"/"function" match that already exists as `kind_name` in src/ui/complete.rs:419 — duplicated mapping; a new kind must be added in two places. Reuse one (make `kind_name` `pub(super)`/move next to `ObjectKind`).
- src/ui/palette.rs:~196 — `match self.everywhere.is_some() { true => .., false => .. }` — match on a bool; use `if/else`.
- src/db/catalog.rs (`SearchHit::column: String`, "empty otherwise") — sentinel empty string for "no column"; `MatchIn::Column(String)` (or `Option<String>`) makes the invalid state unrepresentable and drops the field for Name/Source hits. Taste, not blocking.
- src/ui/app/panels.rs `find_ignoring_case` — collects the whole definition into a `Vec<char>` just to run `windows()`; allocates O(text) per open of a hit. Not a hot path (once per Enter); non-blocking.
- src/ui/app/everywhere.rs `start_everywhere`/`search_answered` — `first.clone()`, `term.to_owned()` twice, `next.clone()`, `run.term.clone()` per answer; avoidable by moving/reordering (e.g. pass `first` by value after cloning once, take `next` by ref into the palette). Minor.

No defect that breaks a standard in this facet.

VERDICT: accept

KANBAN-DONE F-20
