# P-12 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (b31617e; `src/ui/grid.rs`, `src/ui/app.rs`).
Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` 288 passed, 0 failed.
No `#[allow(..)]`, no `clone()`, no allocation per frame (allocations happen only when a copy shortcut fires).

## Findings (minor, none blocking)

- `src/ui/grid.rs:93-95` — `if let Some(current) = selection` re-checks a value that is always `Some` at that point (it was just set from `current` or `moved`). Why it matters: the redundant branch suggests a `None` case that cannot happen. Simpler: `let current = moved.unwrap_or(current); selection = Some(current); copy_shortcut(ui, rs, current);`.
- `src/ui/grid.rs:197-221` — `copy_shortcut` computes two `bool`s (`row`, `cell = !row && …`) and then branches on them again. Why it matters: the shortcut test and its action are split in two places for no gain. A single `if consume(COMMAND|SHIFT, C) { … } else if consume(COMMAND, C) { … }` says the same thing once.
- `src/ui/grid.rs:166` — the doc on `row_tsv` says "for Ctrl+C on a row"; the binding is Ctrl+Shift+C (`copy_shortcut` doc, line 196). Why it matters: the doc states something that isn't true.
- `src/ui/grid.rs:67` / `src/ui/app.rs:573,575` — the `selected: Option<Selection>` parameter is `None` at every call site, and the returned `Option<Selection>` is discarded. Why it matters: it is an API with no user yet. The card requires the new signature, so this is acceptable. P-13 (cell viewer) should become the first real caller, or the parameter should be removed.
- `src/ui/grid.rs:15,78` — the selection is stored under one fixed id (`make_persistent_id("result grid selection")`), and every result set is drawn in the same `ui`. Switching to another result set therefore carries the selection over, clamped to that set's bounds. Why it matters: the state is keyed wider than its owner. Salting the id with the set index (or letting `App` hold the selection per set) keys it correctly. This is a behaviour issue, so it belongs to the functional facet; it is noted here only because the keying choice is code-level.
- `src/ui/grid.rs:166-175` — `row_tsv` writes the header through `export` and then cuts it off with `split_once('\n')`, copying the result twice (`from_utf8`, then `to_owned`). This is acceptable because the card restricts changes to `grid.rs` and `tsv_field` is private to `export`. It is not a hot path. The comment on line 172 documents the invariant the cut relies on.

VERDICT: accept
KANBAN-DONE P-12
