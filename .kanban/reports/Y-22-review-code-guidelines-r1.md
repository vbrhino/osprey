# Y-22 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q`: all clean (1622 passed).

## Findings

- src/ui/tabs.rs:~38 (`NO_FOLDER`) — duplicates `NO_FOLDER` in src/ui/profiles.rs:16 (same "(no folder)", the connection tree's name). Two copies drift; the card wants "the name the connection tree uses". Make one `pub(crate)` and import it. Also: the `tests` module defines `const NO_FOLDER: i64`, which shadows the `&str` const pulled in via `use super::*` — rename the test const (e.g. `FOLDERLESS`).
- src/ui/tabs.rs `show_bar` / `group_of` / `folder_label` — per frame, every tab allocates: `owner_of` clones `folder` and `name` into a `TabOwner` (panels.rs), then `group_of` builds a new `String` for each tab in the row-3 loop, again in `tab_in`, plus `chosen.clone()` x3 for `shown_in`. The bar runs every repaint. Borrow instead: `folder_label(&str) -> &str` (returns `NO_FOLDER` or the folder), `Group = (&str, Option<Environment>)`; own a `String` only when inserting into `shown_in` (or insert only when the key differs). `TabOwner` could borrow from `profiles` too.
- src/ui/tabs.rs `show_bar`, `shown_in` — entries of closed tabs are never dropped, and the two inserts run every frame. Minor: prune on `close`, or insert only on change.

## Not findings
- `kind_icon` extraction in icons.rs, shared with conn_tree: good reuse.
- No `#[allow]`, no dead code seen.

VERDICT: accept

KANBAN-DONE Y-22
