# Q-23 review — code-guidelines — r1

Checked: `git diff build...HEAD`. `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` ok. No `#[allow]` added. The brief's "Standards above" section is absent, so I judged against its idiomatic-Rust list.

Findings (all minor, none a defect):

- src/ui/app/panels.rs:121-125 — `.cloned().unwrap_or_default()` allocates a `String` per key click only to borrow it for `view_command` — borrow instead: `.and_then(|kinds| kinds.get(key)).map_or("", String::as_str)`.
- src/ui/app.rs:554-566 — `KeysScanned` and `ScanFailed` arms duplicate the `link.keys.apply(&event)` + `return` body — fold the `apply` into one place (apply first, then `note_key_kinds` for `KeysScanned`).
- src/ui/app/connection.rs:195-215 — `close_link` removes `databases` but not `key_kinds` / `connect_error` — stale kinds linger after a disconnect (reset only on the next `Connected`). Remove `key_kinds` here for symmetry with `databases`.
- src/ui/app/connection.rs:262-290 — `send_to` and `send_kv` are near-identical, and `thread_stopped` says "the database thread stopped" for a Redis link. The `Backend::Kv(_) => false` / `Backend::Sql(_) => false` arms silently drop a wrongly routed command. Acceptable now; the duplication grows with each backend.
- src/ui/app/ai.rs:23 — doc comment "this round the AI works on SQL only" is a log, not current truth (CLAUDE.md docs rule). Write "The AI works on SQL, not on Redis commands."
- src/ui/app/connection.rs:151-165 — `profile.cfg.clone()` plus password copy now runs before the already-open check, so an already-open profile pays a clone and a Redis re-parse. Cheap, but the early return was before it. Optional: keep the order.

VERDICT: accept

KANBAN-DONE Q-23
