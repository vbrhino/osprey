# S-10 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no dead code.

Findings (taste-level, none blocking):

- src/ui/password_prompt.rs:11 — `#[derive(PartialEq)]` on `PromptAction` is unused (nothing compares it; `answer_password` uses `if let`) — drop it unless it mirrors `FormAction`'s derives.
- src/ui/app/connection.rs:167-177 — nested `match` inside `match`, with `typed.clone()` — could be flattened (`if let Some(typed) = self.session_passwords.get(&id) { typed.clone() } else { ... }`) for readability; the clone is required since the password is owned downstream.

VERDICT: accept

KANBAN-DONE S-10
