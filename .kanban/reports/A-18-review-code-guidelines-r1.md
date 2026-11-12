# A-18 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q`: clean. No `#[allow]` added.

Findings (minor, not defects):
- src/kv/worker.rs:459 — `let words = words(&args);` shadows the imported fn `words`; rename the local (`keywords`) — readability.
- src/kv/worker.rs:459 — every command now allocates a lossy `Vec<String>` copy of the args on top of `args`; only `words[0]`, `words.get(1)` and the read-only gate need text. Acceptable (not a hot path), but `redis::cmd(&words[0])` could borrow the lossy first word only.
- src/kv/command.rs:55,59 — `push_str(&format!(..))` allocates per escaped byte; `write!` into the `String` avoids it. Taste.

VERDICT: accept
KANBAN-DONE A-18
