# A-10 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all clean. No `#[allow]`, no dead code, let-chain `if let` is fine.

Findings (non-blocking):
- src/ui/profiles.rs:349 / src/es/protocol.rs:76 — authority/userinfo parsing (`split_once("://")`, `find('/')`, `rsplit_once('@')`) written twice — two copies can drift; `split_userinfo` could return the stripped host and `without_userinfo` reuse it (or one shared helper). Taste, not a defect: the protocol copy is deliberate defence in depth.
- src/ui/profiles.rs:229 — `password = Some(secret)` overrides a password typed in the password field; an empty `u:@h` yields `Some("")` and an empty keychain write. Behaviour edge, not idiom.
- src/ui/profiles.rs:223 — whole `Profile` cloned on every Save for all kinds; cold path, acceptable.

VERDICT: accept
KANBAN-DONE A-10
