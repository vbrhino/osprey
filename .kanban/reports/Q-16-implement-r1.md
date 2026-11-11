# Q-16 — implement r1

## Changed

- `src/ui/conn_tree.rs` (new): `TreeAction` + `show_tree` with the exact signature from the brief,
  plus private helpers: `show_profile` (row: colour dot, name, environment pill, LOCK when read-only,
  PLUGS/PLUGS_CONNECTED; arrow or name click of a closed profile → `Connect`; double-click →
  `NewQuery`; context menu New query / Connect-Disconnect / Edit / Duplicate / Delete; open profile's
  body = `link.explorer.show(..)` with every `ExplorerAction` wrapped as
  `TreeAction::Explorer { profile_id, action }`), `profile_menu`, `colour_dot`, `link_profile`,
  `listed` (pure grouping: reuses `crate::ui::profiles::grouped`, then filters names and drops
  profiles without an id and folders left empty), `named`/`starts_with` (case-insensitive substring),
  `connection_arrived` (a connection that arrives opens its own branch; a branch the user collapsed
  since stays collapsed). Folder headers are `CollapsingHeader`s with a `New connection here` menu;
  the panel has the filter box and a `New connection` button. 12 tests in `#[cfg(test)] mod tests`.
- `src/ui/mod.rs`: `pub mod conn_tree;`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished` with no warnings, `763 passed; 0 failed; 5 ignored` (lib),
integration 43 ignored / 2 passed as before. Committed on `kanban/Q-16` as
`d2669a9 Q-16: connections tree of folders, profiles and open connections` (not pushed).

## Notes / left open

- `Link.profile` is `Option<Profile>` on this branch (Q-13 shape). Only `link_profile` reads it; if
  Q-15 lands `profile: Profile`, that one line changes.
- The embedded object tree is drawn in a box of `TREE_HEIGHT` (240 px). `Explorer::show` owns a
  `ScrollArea::vertical().auto_shrink([false,false])`, which without that bound swallows the rest of
  the panel and pushes every profile below an open connection off screen. Q-17 may want a different
  height or to give the explorer the panel's remaining height.
- A single click on a **closed** profile also returns `Connect(id)` (not only its arrow): expanding
  and clicking are the same intent there. A click on an open profile does nothing; only a
  double-click asks for `NewQuery`, and the double-click frame never also returns `Connect`.
- `TreeAction::OpenKey` is declared per the architecture and returned by nothing yet (Q-22).
- Nothing uses `show_tree` yet; wiring it into the side panel is Q-17.

KANBAN-DONE Q-16
