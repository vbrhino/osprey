# Y-02 review — code-guidelines (r1)

fmt, clippy `-D warnings`, `cargo test -q`: clean. No `#[allow]` added.

Findings (minor, none a defect):
- src/store/secrets.rs:71 — `profile_account` only forwards to private `account`; make `account` `pub(crate)` instead of a wrapper — dead indirection.
- src/ui/app/passwords.rs:~460 `drop_moved(&mut self, ..)` — never mutates `self`; take `&self`.
- src/ui/app/passwords.rs `write_password`/`put`/`collect` — `password.to_string()` clones a `Zeroizing<String>` into plain `String`s (vault.store takes `&[(String,String)]`); API could borrow `(&str,&str)` and drop the allocations and the manual zeroize loop in `put`.
- src/store/vault.rs `store` — `account.clone()`/`password.clone()` follow from the same owned-tuple API; borrowing slices would avoid them.
- src/store/vault.rs `password()` — decrypts and clones the whole map to read one entry; fine at this size, `remove` + `into_iter` would avoid the clone.
- src/ui/app/passwords.rs `drop_moved` Os arm — `first.and(Err(format!(..)))` allocates for every failure after the first; use `if first.is_ok() { first = Err(..) }`.

VERDICT: accept
KANBAN-DONE Y-02
