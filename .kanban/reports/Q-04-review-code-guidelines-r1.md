# Q-04 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/store/profiles.rs:57 — `Hash` derived on `Kind` with no user yet — speculative; drop unless Q-05 needs it (taste, non-blocking).
- src/store/profiles.rs:193 — `row.get::<_, Option<String>>(13)?` allocates a `String` per row — could read `get_ref(13)?.as_str_or_null()?`; negligible off the hot path (taste, non-blocking).

No `#[allow]`, no dead code, no needless clones, `match` used for kind/nibble. Idiomatic.

VERDICT: accept
KANBAN-DONE Q-04
