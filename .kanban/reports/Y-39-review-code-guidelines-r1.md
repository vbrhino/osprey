# Y-39 review: code-guidelines (r1)

Gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green. No `#[allow]` added.

Findings (all minor, none block):
- src/ui/key_header.rs:82 — `if unit == "B" { format!("{length} B") } else { format!("{length} {unit}") }` — both arms give `"{length} {unit}"`; dead branch. Drop the `if`.
- src/ui/key_header.rs:117 — `encoding_text`/`length_text`/`memory_text` return a fresh `String` per pill per frame (`show` runs every frame); `encoding_text` only copies a borrowed `&str`. Return `Cow<'_, str>`/`&str` for the constant and borrowed cases.
- src/kv/reply.rs:158 — `String::from_utf8(bytes.clone())` clones before validating; `std::str::from_utf8(bytes).ok().map(str::to_owned)` allocates only on success.
- src/kv/reply.rs (ttl_of) — binding named `seconds` holds milliseconds (PTTL); rename `millis`.
- src/kv/reply.rs (key_header) — `(at > 0).then(|| replies.first()).flatten().and_then(count_of)` is roundabout; `replies.first().filter(|_| at > 0).and_then(count_of)` or an `if`.
- src/kv/protocol.rs, src/kv/reply.rs — `std::time::Instant` spelled inline twice; import it.

VERDICT: accept

KANBAN-DONE Y-39
