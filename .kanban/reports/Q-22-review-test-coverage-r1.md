# Q-22 review — test-coverage (r1)

fmt, clippy, `cargo test` all green (829 passed).

Findings:

1. src/ui/key_tree.rs:~430 (`children_groups_on_the_colon_with_folders_first`) — the input is already in sorted order for both folders (2, 3) and keys (1, 9), so the test passes if the BTreeMap sort is replaced by first-seen order. AC "each sorted" is not tested. Fix: put the input out of order (`user:9` before `user:1`, `user:3:a` before `user:2:cart`).
2. src/ui/key_tree.rs:~430 — `children(keys, "")` (the root listing, used by `show`) is never tested directly; the prefix `""` and a key equal to the prefix itself (`user:` under `user:`, empty name) are uncovered edge cases of the pure helper.
3. src/ui/key_tree.rs:~478 (`a_prefix_is_scanned_once_until_it_is_answered`) — only the Ready path of "until answered or failed" is checked after apply; the Failed → re-request path is covered in the next test, fine. But a second `apply` of an already-answered event (duplicate/stale after Ready) is not asserted to return false; `store` only matches `Loading`, a bug accepting any state would pass.
4. src/ui/key_tree.rs:`covering` — "closest complete scan" (`max_by_key` on prefix length) and "an incomplete ancestor is skipped" are untested. Only one complete scan exists in any test, so choosing the shortest or an incomplete ancestor would pass. This is pure, testable logic (`source`/`covering`) behind the AC "expands without a new scan when inside an already complete scan, else scans".
5. src/ui/key_tree.rs:enter test — asserts only that `Scan("user:")` is sent; not that the root then lists `children(keys, "user:")` (the `self.root` assignment). A bug that scans the prefix but keeps rendering the old root passes. Also Enter on an already-scanned prefix (no second scan) and Enter with empty text are not covered.
6. src/ui/key_tree.rs:`reset` — public, no test. A bug leaving `scans`/pending ids in place (or not clearing `root`/`filter`) passes; Q-23 depends on it for new connections.
7. src/ui/key_tree.rs:`show_node` failed-retry (`header_response.changed()` + `Failed`) — no test that collapsing/expanding a failed folder re-sends the scan, nor that the failure message is shown. `changed()` on a CollapsingHeader response may never fire, in which case the retry promised by the docs is dead; the `request` half is tested, the wiring is not.

VERDICT: rework

KANBAN-DONE Q-22
