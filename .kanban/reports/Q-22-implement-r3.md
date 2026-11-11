# Q-22 — implement, round 3

The brief re-sent the test-coverage r1 findings unchanged; findings 1, 2, 3, 4, 6 and 7 were closed
in round 2 (commit `408d58e`) and are still green on this branch. What was genuinely open was the
tail of finding 5. One file: `src/ui/key_tree.rs`.

## Changed this round

`enter_in_the_filter_box_scans_what_is_typed` → `enter_in_the_filter_box_moves_the_tree_to_what_is_typed`,
now driving the whole filter interaction:

- the root scan is answered first, so the tree really lists `user 2` / `order 1` before narrowing;
- type `user:` + Enter → `Scan("user:")`, answered → the tree lists `2 1` and no longer `user 2`;
- **Enter on an already-scanned prefix**: click the box, Enter again → no scan asked;
- **Enter with empty text**: click the box, Ctrl+A, Backspace, Enter → no scan asked (the root was
  scanned already) and the tree lists `user 2` again, i.e. the root moved back to `""`.

New test helper `press_with(key, modifiers)`; `press` now delegates to it.

Focus detail that cost a frame: Enter commits and drops focus, so the clearing keystrokes only land
after the box is clicked again — the test clicks it once per Enter.

## Findings, state on this branch

| # | Finding | Test |
|---|---|---|
| 1 | "each sorted" untested (input was pre-sorted) | `children_groups_on_the_colon_with_folders_first`, input shuffled |
| 2 | `children(keys, "")`, key equal to the prefix | `children_at_the_root_lists_every_branch_and_a_bare_prefix_is_a_key` |
| 3 | second `apply` of an answered request | asserted false in `a_prefix_is_scanned_once_until_it_is_answered` |
| 4 | closest complete scan / incomplete entry skipped | `a_prefix_lists_from_the_closest_complete_scan`, `an_incomplete_scan_lists_no_children` |
| 5 | Enter also moves the root; Enter on a scanned prefix; Enter with empty text | `enter_in_the_filter_box_moves_the_tree_to_what_is_typed` — closed this round |
| 6 | `reset` | `reset_forgets_every_scan_and_the_narrowed_prefix` (and `reset` clears `root`/`filter`) |
| 7 | failed folder: message + retry wiring | `a_failed_folder_says_so_and_asks_again_when_clicked` |

Mutation checks this round (both reverted): Enter ignoring an empty box (`if !prefix.is_empty()`) →
this test red; `request` without its pending guard → this test and the once-per-prefix test red.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy no warnings; `cargo test -q` → `834 passed; 0 failed; 5 ignored` (lib),
`2 passed` (example), 43 + 16 live tests ignored. `cargo test --lib key_tree` → `12 passed`.
Log: `.kanban-out/Q-22-verify-r3.log`.

## Commit

`58aa026 Q-22: Enter again, or with the box cleared, asks no second scan and moves the tree back to
its root`. Not pushed.

## Left open

- A collapse click of a failed folder also re-asks (architecture r1, non-blocking): the retry is
  keyed on the header click on purpose — egui draws no body on the frame a branch opens when
  animations are on, so any guard on openness would make the retry dead in the real app.
- Per-frame cost of `children` and `covering` over all keys/scans (architecture and code-guidelines
  r1, non-blocking): cache nodes per prefix in a later card if Q-23 shows jank.
- App wiring stays out of scope: `app.rs` still ignores `KeysScanned`/`ScanFailed` (Q-23).
- Functional review has not reported on this card yet; nothing from it to act on.

KANBAN-DONE Q-22
