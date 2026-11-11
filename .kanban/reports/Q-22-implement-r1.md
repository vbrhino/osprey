# Q-22 — implement, round 1 (round-4 steer)

## Changed

- `src/ui/key_tree.rs` — one test helper fixed, `Drawn::asked` now returns owned `Vec<String>`
  instead of `Vec<&str>` borrowed from the temporary `self.scans()` returned by that same call
  (`E0515`). Call sites needed no change: `Vec<String>` compares against `["user:"]` and
  `Vec::<&str>::new()`. `cargo fmt` reformatted four `assert_eq!` blocks the WIP commit left dirty.
- No production code changed: the seven tests all passed on their first run, so nothing was exposed.

Module and tests as committed before this round; `src/ui/mod.rs` already declares `pub mod key_tree;`.

## Acceptance criteria, as tested

| Criterion | Test |
|---|---|
| `children` groups on ':', folders first then keys, each sorted, folder prefix + count | `children_groups_on_the_colon_with_folders_first` |
| `request` once per prefix until answered; unique request ids | `a_prefix_is_scanned_once_until_it_is_answered` |
| `apply` stores only the answer awaited for that prefix; a failed prefix is asked again | `an_answer_counts_only_for_the_request_pending_for_that_prefix` |
| folder inside a complete scan expands without a new `Scan` | `a_folder_inside_a_complete_scan_expands_without_a_scan` |
| incomplete scan shows `more keys exist — narrow the prefix`; a folder not covered scans its own prefix | `an_incomplete_scan_says_more_keys_exist` |
| key row shows its type in weak text; a click returns `Open(key)` | `clicking_a_key_opens_it_and_its_type_shows_beside_it` |
| Enter in the filter box scans what was typed as prefix | `enter_in_the_filter_box_scans_what_is_typed` |

All seven run: `cargo test --lib key_tree` → `7 passed; 0 failed`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy no warnings; `cargo test -q` → `829 passed; 0 failed; 5 ignored` (lib),
`2 passed` (example), 43 + 16 live tests ignored. Log: `.kanban-out/Q-22-verify.log`.

## Commit

`49e8a7a Q-22: the key tree's tests compile and pass` (on top of the three WIP commits). Not pushed.

## Left open

- The app does not use the tree yet: `app.rs:529` still ignores `KeysScanned`/`ScanFailed`, and
  `Backend::Kv` is not wired into a panel — that is Q-23.
- Untested on purpose: the `Failed` row's retry-by-collapse-and-expand path in `show_node` (the
  `request`-again half of it is covered by `an_answer_counts_only_for_the_request_pending_for_that_prefix`).
- No live-Redis run for this card: it is UI-only, no server touched.

KANBAN-DONE Q-22
