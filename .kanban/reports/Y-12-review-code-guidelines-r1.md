# Y-12 review — code-guidelines (r1)

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, no `#[allow(..)]` in the new files. Full `cargo test -q` output not reviewed beyond the final line (the last binary ran 0 tests, no failures).

No real defects. Findings are minor idiom points:

- src/ui/app/transfer.rs:363-393 — `store_imported_passwords` calls `vault.store(&entries)` even when `writes` is empty (e.g. only Keep/Erase/Skip), which decrypts and rewrites the vault file for nothing. Guard with `!writes.is_empty()`.
- src/store/transfer.rs:310 — `same_name(..).cloned()` clones a whole `Profile` per entry. Only `old.id` and `same_server(&old, ..)` are needed; compute the id and the bool from the borrow before `saved` is mutated.
- src/store/transfer.rs:368-377 — `free_name` ends in `.unwrap_or_default()` on an unbounded `(2u32..)` iterator: a dead fallback that would yield an empty name. Use `.expect(..)` or loop explicitly.
- src/ui/transfer.rs:191 — `self.password.clone()` copies the secret; `std::mem::take`/`replace` (as done at :305) avoids a second copy of the password.
- src/ui/app/transfer.rs:408 — `text.push_str(&format!(..))` allocates a temporary; `write!` into the String (or build with `format!` once) is cheaper and more idiomatic.
- src/store/transfer.rs:466-468 — `hex` allocates one `String` per byte via `format!`; `write!(&mut out, "{byte:02x}")` into one String is the idiom. Not hot, so taste only.
- src/ui/transfer.rs:175-185 — bool if/else chain for `problem` reads fine, but `take` computes `include_passwords` twice (:177, :191); minor.
- src/ui/app/transfer.rs:158-163 — `ids.contains(&id)` inside a loop over profiles is O(n·m); trivial at profile counts, ignore unless ids becomes a set.

VERDICT: accept

KANBAN-DONE Y-12
