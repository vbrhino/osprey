# R-17 review — code-guidelines, round 1

fmt, clippy `-D warnings` and tests (10) pass. No `#[allow]`, no dead code.

- src/ui/index_tree.rs:~175 (`rows`) — `item.name.to_lowercase()` allocates a `String` per entry per frame, also for entries `show_rows` never draws — hot path; lowercase the needle once (done) and compare allocation-free (e.g. `eq_ignore_ascii_case` window / cache lowercase names in `Loaded::Ready` at `apply`). Minor.
- src/ui/index_tree.rs:~285 (`show_row`) — `item.detail.starts_with("alias")` infers kind from display text; breaks silently if the worker's detail wording changes (worker.rs:305). Minor; acceptable as `Item` has no kind field.
- src/ui/index_tree.rs:~225 (`sorted(items, by_name: bool)`) — bool flag parameter selects behaviour; two call shapes would read clearer (sort in the indices branch of `apply`). Taste.

VERDICT: accept

KANBAN-DONE R-17
