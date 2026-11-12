# X-01 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no dead code (`entry()` removed, `found`/`gone` still used), no needless clones on hot paths.

Findings (nits, none blocking):

- src/store/db.rs:~170 — `open_default` does `eprintln!("{error}")` and then returns the same error as `StoreError` — reported twice if the caller also shows it. Drop the `eprintln!` unless the caller is known to swallow it.
- src/store/db.rs:~205 — `LEGACY_APP` is declared between `impl Store` and `move_legacy_data`, away from `STORE_FILE`. Taste: group the two consts at the top.
- src/diag/mod.rs:203 — `"osprey"` app name is now a third literal (with db.rs `project_dirs` and the secrets service). Taste only; the acceptance grep does not require sharing.

VERDICT: accept
KANBAN-DONE X-01
