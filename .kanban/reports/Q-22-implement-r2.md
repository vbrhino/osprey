# Q-22 — implement, round 2

Rework round 2: the seven test-coverage findings. One file: `src/ui/key_tree.rs`.

## Code changes (each also named by a reviewer)

- `reset` now clears `root` and `filter` with `scans` — reconnect kept the old server's narrowed
  prefix and rescanned it (architecture r1 finding 1, needed for finding 6 below).
- Module doc: a folder is listed from a complete scan above it when there is one, not always
  scanned itself (code-guidelines r1: doc misstated behaviour).
- `show`: the two `if let Some(command) = self.request(..)` blocks folded into
  `actions.extend(self.request(..).map(KeyTreeAction::Send))` (code-guidelines r1).
- Tests no longer reach into `tree.scans` / `Loaded`: the `scanned` helper is gone and every
  assertion goes through `request`, `apply` or what a frame paints (code-guidelines r1).

No behaviour change in `children`, `request`, `apply`, `source`/`covering` or the failed-folder
retry: the new tests pass against the committed logic.

## Findings, and the test that now covers each

| # | Finding | Now |
|---|---|---|
| 1 | input pre-sorted, "each sorted" untested | `children_groups_on_the_colon_with_folders_first` input shuffled (`user:9`, `user:3:a`, `order:9`, `user:1`, `user:2:prefs`, `user:2:cart`) — first-seen order would give folders 3,2 and keys 9,1 |
| 2 | `children(keys, "")` and a key equal to the prefix uncovered | new `children_at_the_root_lists_every_branch_and_a_bare_prefix_is_a_key`: root prefix lists folders `order`/`user` sorted; `user:` under `user:` is a `Key` with an empty name, still opening `user:` |
| 3 | a second `apply` of an answered request not asserted false | added to `a_prefix_is_scanned_once_until_it_is_answered` |
| 4 | `covering`: closest complete scan, incomplete entry skipped | new `a_prefix_lists_from_the_closest_complete_scan` (root narrowed to `user:` lists `2 2` from its own scan, not `2 1` from the wider one — `min_by_key` fails it) and new `an_incomplete_scan_lists_no_children` (a complete `""` scan still lists `user:1` while the incomplete `user:` scan lists nothing — dropping the `complete: true` filter fails it) |
| 5 | Enter asserted only as a `Scan`, not as the new root | `enter_in_the_filter_box_scans_what_is_typed` extended: after the answer the tree lists `2 1` and no longer `user 2` |
| 6 | `reset` untested | new `reset_forgets_every_scan_and_the_narrowed_prefix`: after reset the frame asks `Scan("")` again and the box is empty |
| 7 | failed-folder message and its retry unwired/untested | new `a_failed_folder_says_so_and_asks_again_when_clicked`: the `ScanFailed` message is painted, and clicking the folder's header asks `Scan("user:")` again under a new request id. The wiring does fire — `header_response.changed()` is set by `CollapsingHeader` on the click frame, before the body is drawn, so it does not depend on the open animation |

Mutation checks (each reverted): dropping the `complete: true` filter → 3 tests red; `max_by_key`→
`min_by_key` → 1 red; `reset` keeping root/filter → 1 red; removing the retry push → 1 red;
`show` not setting `self.root` → 3 red.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy no warnings; `cargo test -q` → `834 passed; 0 failed; 5 ignored` (lib, +5
tests), `2 passed` (example), 43 + 16 live tests ignored. `cargo test --lib key_tree` → `12 passed`.
Log: `.kanban-out/Q-22-verify-r2.log`.

## Commit

`408d58e Q-22: tests for which scan a prefix lists from, reset, the filter and a failed folder`.
Not pushed.

## Left open

- Enter on an already-scanned prefix and Enter with empty text are not driven through the UI: both
  end in `request(prefix)` returning `None`, which `a_prefix_is_scanned_once_until_it_is_answered`
  asserts directly — a second UI frame for the same bug.
- A collapse click of a failed folder also re-asks (architecture r1, non-blocking): the retry is
  deliberately keyed on the header click, because egui draws no body on the frame a branch opens
  when animations are on, and any guard on openness would make the retry dead in the real app.
- Per-frame cost of `children` and `covering` over all keys/scans (both reviewers, non-blocking):
  cache nodes per prefix in a later card if Q-23 shows jank.
- App wiring stays out of scope: `app.rs` still ignores `KeysScanned`/`ScanFailed` (Q-23).

KANBAN-DONE Q-22
