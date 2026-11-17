# Y-51 review — architecture, r1

Checked: `git diff build...HEAD` (6 files), fmt, clippy `-D warnings`, `cargo test -q` (2008 pass). Threading untouched; no new module, dependency or `lib.rs`/`mod.rs` change.

Findings:

1. `.kanban/architecture.md:966` — `pub fn show_tree(...)` is gone, replaced by `conn_tree::Panel::show` + `Ctx` — the doc still names the removed free function. Rewrite the entry as current truth (`Panel`, `Ctx`, `TreeAction`). Not a code defect.
2. `src/ui/conn_tree.rs` (`Listing::refresh`, key `filter` + `revision` + `count`) — `count` duplicates `revision`: the only writer of `App::profiles` is `reload_profiles` (`connection.rs:591`), which bumps the revision. A second invalidation key hides a missed bump instead of failing it. Taste; keep only if a test needs it.
3. `src/ui/conn_tree.rs:1700-1715` (test `a_folder_longer_than_the_panel…`) — the `Seed 0000`/`!Seed 0999` assertion is written twice, verbatim. Dead duplicate.
4. `src/ui/conn_tree.rs` (`Panel::show`, `for folder in folders`) — folders are not virtualised, only the members inside one. Hundreds of one-profile folders still lay out every header per frame. Within the card's wording ("rows"); note it in case the 1 000-profile perf target is measured with many folders.
5. `src/ui/conn_tree.rs` (`show_members`) — `members[at..].iter().position(&whole)` hashes every member id against `open` and `failed` each frame, so cost is O(n) lookups per idle frame. It is cheap, but not "zero"; the p95 ≤ 1 ms target has no measurement in the diff (no bench or timing test). Confirm the number outside the tests.

No defect in the facet: the cache lives on the tree (`Panel` on `App`), is rebuilt on revision, filter or count change, and is covered by a build counter (1 build over 10 idle frames, +1 per edit, +1 per filter). The viewport layout uses `branch_row_height`, as the object tree does. `profiles::grouped` is kept for the other callers (`transfer`, `profiles` tests); `list_order` and `folder_label` are shared, not duplicated. Changes outside `conn_tree.rs` are the minimum needed (app field, revision bump, view wiring).

VERDICT: accept

KANBAN-DONE Y-51
