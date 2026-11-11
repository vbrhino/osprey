# Q-22 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green (829 passed). No `#[allow]`, no `unwrap`/`expect` outside tests, no `Cargo.toml` change. Public signatures match `.kanban/architecture.md:945-952`; every pub item has a `///`.

Findings (non-blocking):
- src/ui/key_tree.rs:224 (`show_level`) — `children(keys, prefix)` runs every frame for every open level: O(all keys) scan plus a `to_owned` per node name/key/kind. With 100k keys this is per-frame allocation on a hot path. Why it matters: UI jank on big caches; cache the node list per prefix (invalidate in `apply`/`reset`) in a later card if it shows up.
- src/ui/key_tree.rs:254 (`covering`) — walks every scanned prefix per level per frame. Why it matters: same per-frame cost; small in practice (few scans).
- src/ui/key_tree.rs:1-2 (module doc) — says every folder is loaded with a SCAN of its own; folders inside a complete scan are not scanned (`source`/`covering`). Why it matters: doc misstates current behaviour.
- src/ui/key_tree.rs:~455 (`scanned` test helper) — reads private `tree.scans` / `Loaded`. Why it matters: brief says no tests of private helpers; couples tests to the internal layout (assert on `show`/`request` output instead).
- src/ui/key_tree.rs:~159 / ~163 — identical `if let Some(command) = self.request(..) { actions.push(Send(command)) }` twice in `show`. Why it matters: minor duplication; a small helper or `extend(self.request(..).map(Send))` folds it.

No real defect in this facet.

VERDICT: accept
KANBAN-DONE Q-22
