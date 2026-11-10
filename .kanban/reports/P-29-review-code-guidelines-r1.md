# P-29 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]`, no dead code.

Findings (taste only, none blocking):
- src/ui/settings.rs `split_command` end — `words.remove(0)` shifts the vec; `words.into_iter()` + `next()` avoids it. Negligible on a one-line command.
- src/ui/settings.rs `show_list` — `command_line(provider)` allocates a `String` per provider per frame. Fine for a short list; cache only if the list grows.

VERDICT: accept
KANBAN-DONE P-29
