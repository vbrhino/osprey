# Y-33 review — code-guidelines r1

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`: clean. No `#[allow]`, no non-test `unwrap()`. Every new fn, struct and const in `src/pulsar` has a `///` line. I did not run `cargo test`.

Findings:

- src/pulsar/token.rs:74-82 and src/pulsar/worker.rs:32,339-345 — the "cut an error body at 300 bytes on a char boundary" logic is written twice, each with its own `ERROR_EXCERPT = 300`. `src/es/worker.rs:37,587` has a third copy. — Duplication; the copies drift. Make `worker::excerpt` `pub(super)` and call it from `token::mint`, then drop the constant in token.rs.
- src/pulsar/token.rs:93 — `LONGEST_LIFETIME.as_secs().min(UNKNOWN_LIFETIME.as_secs())` always evaluates to `UNKNOWN_LIFETIME`, because 300 < 86400. — Misleading dead logic. Use `UNKNOWN_LIFETIME.as_secs()`.
- src/pulsar/worker.rs:305-319 — `authorize` mints into `open.token`, then reads it back through `.as_ref().ok_or_else(|| "no token was minted")`. That error branch is unreachable. — Avoidable branch; build the header from the freshly minted token instead. For example, `match &open.token { Some(token) if token.usable(now) => token.header(), _ => { let token = mint(..)?; let header = token.header(); open.token = Some(token); header } }`.
- src/pulsar/protocol.rs:122 — `client_secret: cfg.password.clone()` copies the secret into another `String`. — Minor. `from_conn` could take `ConnConfig` by value, if its callers can give it up. Skip it if they cannot.
- src/pulsar/reply.rs:31 — `names.push(name.clone())` clones each field name. — Minor. The `position` scan is O(columns) per field, which is fine at this size. No action.

VERDICT: accept

KANBAN-DONE Y-33
