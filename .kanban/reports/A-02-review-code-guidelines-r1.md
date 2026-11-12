# A-02 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no dead code, no needless allocation on hot paths.

Findings (minor, non-blocking):

- src/db/worker.rs:~640-700 — `lost = loses_connection(&error); failed = Some(error.to_string());` repeats at four sites in `execute` — a small helper/closure would cut the repetition; taste, not a defect.
- tests/live.rs:~1965 — comment "kept in its slot, it failed every later query with 'left out of sync'" narrates past behaviour; guideline says docs state current truth. Rewrite as what the test pins.
- tests/live.rs:~436 — `corrupting_proxy` nests two spawned threads and several `unwrap()`s; acceptable in test code, but the inner copy thread is never joined (harmless: ends on socket close).

No real defects in this facet.

VERDICT: accept
KANBAN-DONE A-02
