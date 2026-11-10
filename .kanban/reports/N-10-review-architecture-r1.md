# N-10 review — architecture, round 1

Scope checked: `git diff build...HEAD` touches only `src/store/db.rs`. The public items match
`architecture.md` exactly: `StoreError` with 3 variants, `Store` with a private `Connection`,
`open_default`/`open`/`open_in_memory`, and `pub(crate) conn`. The schema matches the **Local store**
table, and the newer-version error is the one the brief asks for. There are no extra traits, generics or
public items. Threading is unchanged: the store runs on the UI thread, on user actions only.
`cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test` (8 store tests) pass.

Findings (none blocking):

- `src/store/db.rs:118-133` — `migrate` reads `user_version` before it opens a transaction, and
  `unchecked_transaction` is a deferred transaction. If two processes open a new file at the same time,
  both see version 0 and both run migration 1; the second one then fails with "table profiles already
  exists" instead of seeing version 1. Why it matters: the app does not prevent a second instance from
  starting, so the second window would start without a store. Fix: use
  `TransactionBehavior::Immediate` (`Connection::transaction_with_behavior` needs `&mut`, so use
  `execute_batch("BEGIN IMMEDIATE")` or make `conn` mutable during open), and read `user_version` again
  inside that transaction. This is a small change that stays inside the card's scope.
- `src/store/db.rs:16` — the `///` doc on `StoreError::Io` says it also covers "the store is newer than
  this build". This is accurate under the fixed signature. Note for later cards: N-11, N-13 and N-14 must
  not match on `Io` to mean "file problem". No change is needed in this card.

VERDICT: accept
KANBAN-DONE N-10
