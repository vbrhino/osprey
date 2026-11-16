# Y-22 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` "Tab bar" section. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: all green.

Contract: `TabOwner` fields and `Tabs::show_bar(&mut self, ui, owner_of: impl Fn(Option<i64>) -> Option<TabOwner>)` match architecture.md exactly. One flat `Vec<Tab>`, memory by tab id, no new traits or generics. Threading untouched (pure UI, no channels).

## Findings

- src/ui/tabs.rs:`band` (label `environment.label().to_uppercase()`) — architecture.md and the card say `PRODUCTION · <profile>`; `Environment::label()` is the short form, so the band reads `PROD · shop`. The test pins `PROD · shop`, so spec and code diverge. Fix the doc or use the long name. Low; not a structural defect.
- src/ui/tabs.rs:`group_of` / `NO_CONNECTION` — a real folder named `No connection` has the same group key as the unbound tab group (`(String, Option<Environment>)` with a string sentinel). The rows would merge the two. Edge case; an enum key (`Folder(String)` / `Unbound`) would remove it. Optional.
- src/ui/tabs.rs:`show_bar` — `owners` clones `folder` and `name` for every tab on every frame (`owner_of` returns owned `TabOwner`). That matches the fixed signature, so it is a cost of the contract, not of the card. Negligible at tab counts in practice.
- Scope: the card also touches `ui/icons.rs` (`kind_icon`), `ui/theme.rs` (`pill_selected`, `fill_text_color`), `ui/conn_tree.rs` (uses `kind_icon`), `ui/app/panels.rs` (builds `TabOwner`), `tests/uat/*`. architecture.md names only `tabs.rs`. Each is the minimal supporting change, and `kind_icon` removes a duplicated map rather than adding one. Acceptable; record it in the card log.
- `shown_in` is never pruned (closed tab ids stay). Bounded by tabs opened per session; no action needed.

VERDICT: accept

KANBAN-DONE Y-22
