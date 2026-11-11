# Q-23 — App: Redis connections — implement r3

Round 3: one open architecture finding from r2 (r1's other findings were confirmed fixed).

## Finding fixed

`src/ui/app/connection.rs:199` — `close_link` removed `databases` but not `key_kinds`, so the key→TYPE
data a Redis connection's scans reported survived its close until the next `Connected`. My r2 report
claimed this line was added; the r2 edit batch had been rejected as a whole, so it never landed.

Fix: `self.key_kinds.remove(&profile_id);` next to `self.databases.remove(&profile_id);`.

## Test

`src/ui/app/tests/redis.rs`
- `a_closed_connection_takes_its_key_kinds_with_it` — scan files a key's kind, `disconnect_link` drops
  it. Mutation-checked: with the line removed the test fails
  (`closing the connection drops what its scans reported: Some({"config": "hash"})`).
- the scan of `the_key_tree_lists_keys_and_a_click_opens_one_with_its_command` is factored into
  `answer_first_scan`, used by both tests; the stale claim about the TYPE fallback was moved off that
  test's comment (it is covered by `a_key_of_unknown_kind_is_opened_with_type`, and the comment there
  now matches what the code does).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; `851 passed; 0 failed; 5 ignored` (lib), integration suites unchanged.

## Commit

- `918d653 Q-23: a closed connection drops the key kinds its scans reported`

## Left open

- **Completion is only half off for Redis tabs** (AC 4). `ui/editor.rs` is outside the card's
  boundaries: a Redis tab gets an empty catalog, so no table/column candidates, but `complete()`
  still offers SQL keywords and the popup still opens on Ctrl+Space or a word character. Fully off
  needs a switch in `editor::Editor::show` — a card for `ui/editor.rs`, not this one.
- The editor's Explain button cannot be greyed out from here; on a Redis tab it is refused in
  `run.rs::explain` with "a Redis connection has no execution plan" in the status line and sends
  nothing.
- Overseer: fold `TreeAction::Kv { profile_id, command }` and the `failed: &HashMap<i64, String>`
  parameter of `conn_tree::show_tree` into architecture.md's fixed interface.
- Live check on 127.0.0.1:16379 (browse, open a hash, `GET` allowed / `SET` refused) is the
  overseer's criterion, not run here.

KANBAN-DONE Q-23
