# P-08 review — code-guidelines r1

fmt, clippy `-D warnings`, `cargo test -q`: clean (308 passed; live tests ignored).

- tests/live.rs `definition_text`: `text.clone()` allocates; return `&str` (like `objects_of` borrows) — minor, test code only.
- tests/live.rs `definition_text` / `objects_of`: `..` in the `Event::Definition` / `Event::Catalog` patterns ignores nothing (all fields are named) — dead syntax, drop it. Minor.
- src/db/worker.rs Definition arm: nested `match` inside `Some(..)` could be flattened, but fine; no action.

No `#[allow]`, no dead code, no needless clones in `worker.rs`.

VERDICT: accept
KANBAN-DONE P-08
