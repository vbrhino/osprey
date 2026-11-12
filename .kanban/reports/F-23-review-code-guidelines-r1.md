# F-23 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]` in the new code.

Findings (non-blocking):
- src/model/schema_diff.rs:~118 (`lines_of`) — builds a `String` key per line (`to_owned` or `split_whitespace().join`) for every object, including identical objects and only-left/only-right objects, where keys are never used — allocation on the 5 000-object hot path. Use `Cow<'a, str>` for the key (borrow when not ignoring whitespace), build keys only in `diff`, and skip the diff when `object.text == other.text`.
- src/ui/schema_compare.rs:161-175 (`start`) — `side.profile_id?` returns early after the left side is already set to `Reading`; left would stay `Reading` forever. Unreachable today (button is disabled unless both ready), but the early exit is misleading; take the ids first, then mutate.
- src/ui/schema_compare.rs:255,270 — the same `connections.iter().find(profile_id == side.profile_id)` runs twice in `pick_side`; look it up once.

VERDICT: accept

KANBAN-DONE F-23
