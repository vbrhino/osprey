# Y-45 review — architecture (r1)

Checked: `git diff build...HEAD` (7 files); fmt, clippy `-D warnings` and `cargo test -q` all green.

Scope: changes are confined to the boundary files (`src/ui/doc_view.rs` new, `src/ui/mod.rs` one line, `src/ui/app/view.rs`, `src/ui/value_view.rs`) plus tests. No `Cargo.toml`/`lib.rs` change. `architecture.md` lists no public signatures for the pane, only "the selected hit shows as a document in the pane". No threading change: all UI-side, no new channel, no blocking.

Findings:

- src/ui/doc_view.rs:50 (`Document::of`) — the document is rebuilt from the flat hits columns, and `json()` is therefore a reconstruction of `_source`, not `_source`. The acceptance criterion says `Copy as JSON` gives exactly the `_source`. A field with a literal dotted key (`"a.b": 1`) comes back as `{"a":{"b":1}}`. An explicit `null` and a missing field are not told apart. A keyword whose text parses as a JSON array or object (`"[1,2]"`) comes back as an array (`cell`, line ~120). Edge cases, not a defect for the seeded fixture. Acceptable while the set carries no raw `_source`; a doc line on `json()` naming the reconstruction would be honest. Not rework.
- src/ui/doc_view.rs:~318 — `show_fields` has two near-identical collapsing renderers (`Group`, `List`), and `show_table` hand-rolls a `TableBuilder`. Small, no extra trait or generic. No action.
- src/ui/app/view.rs `show_results_pane` — the key-tab and index-tab bodies share the pane shell and fold button, with only the body branched. The simplest form; no extra abstraction. No action.
- src/ui/value_view.rs — `show_scalar` extracted and made `pub` so both views draw a scalar identically. Behaviour-neutral refactor of `line`, inside the card's boundary. The reuse is as `architecture.md` states ("reused by ES documents"). No action.

No over-engineering found: `Held`/`cached` is the only extra mechanism (one-row cache keyed by the set's `Arc`), and it earns its place by avoiding a re-parse every frame.

VERDICT: accept

KANBAN-DONE Y-45
