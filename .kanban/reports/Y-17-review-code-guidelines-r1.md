# Y-17 review — code-guidelines r1

fmt, clippy (-D warnings) and tests pass (1590 ok).

- src/ui/profiles.rs:127 — `let mut profile = profile;` rebinding — take `mut profile: Profile` in the signature instead. Nit.
- src/ui/profiles.rs:~569 (`default_encrypt`) — `host.trim().to_ascii_lowercase()` allocates a String on every host keystroke for a prefix check — use `trim_start().get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://"))`. Nit, not a hot path.
- src/ui/profiles.rs:~316 — trust box is hidden when TLS is off but `trust_cert` keeps its old `true`; the stale value persists on save. Behavioural, not idiom; not blocking this facet.

No `#[allow]`, no dead code, no needless clones, `match` used for the per-kind default.

VERDICT: accept

KANBAN-DONE Y-17
