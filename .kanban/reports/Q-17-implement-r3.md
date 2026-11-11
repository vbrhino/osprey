# Q-17 — implement, round 3

One finding from the round-2 test-coverage review: the database-list test only looked at the bar of
the connection that answered last.

## Changed

`src/ui/app/tests/tree.rs` — `the_bar_offers_the_databases_of_its_own_connection`:

- the two connections are now `erp` on database `shop` and `shop` on database `orders`, so a
  database name is never also a profile label and the selector is the thing being clicked;
- each connection answers its own `Explore { node: Databases }` ask — `erp` with `shop, archive`,
  `shop` with `orders, ledger`;
- the bar of the connection on screen (`shop`) is opened and checked: offers `ledger`, not `archive`;
- `app.tabs.select(0)` then opens the bar of the connection that is **not** on screen (`erp`) and
  checks the other way round: offers `archive`, not `ledger`.

The comment above the test now names the bug the test can actually catch: one list every answer
overwrites, or a list kept under the connection on screen instead of the one that answered.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
fmt and clippy clean; `cargo test -q`: **808 passed, 0 failed, 5 ignored**.

Probed against the two wrong-keyings the review named, each reverted and run, then restored:

| wrong keying | result |
| --- | --- |
| one shared list, every answer overwrites (`databases.clear()` before each insert) | FAILED — `the other connection keeps the list it answered with` |
| answer filed under `sync_active_tab()` instead of the event's `profile_id` | FAILED — same assertion |

Commit on `kanban/Q-17`: `245e8e1`. Nothing pushed.

## Left open

- `TreeAction::OpenKey` opens a key tab but is untested: the Redis key tree is Q-23's card.
- `App::databases` stays a map parallel to the link's `Explorer` cache (`Explorer` has no getter and
  `Link` is outside this card); it is cleared on connect and close and refilled by the `Databases`
  answer, now covered for both connections by the test above.

KANBAN-DONE Q-17
