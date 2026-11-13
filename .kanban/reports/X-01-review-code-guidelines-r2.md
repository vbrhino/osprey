# X-01 review — code-guidelines, round 2

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — clean (1467 passed, 0 failed).

Round 1 had only nits (none blocking). Delta since: 568eae7, 0af1e76 — tests only (db.rs, secrets.rs, tests/live.rs rename).

- New tests: no `#[allow]`, no dead code, no needless clones; test doubles (`WriteDenied`, `DeleteDenied`) are used. No new defect.
- Round-1 nits (eprintln in `open_default`, const placement, third `"osprey"` literal) unchanged; taste only, not blocking.

VERDICT: accept
KANBAN-DONE X-01
