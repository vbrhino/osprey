# Y-01 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean (1471 passed). No `#[allow]` added, no dead code found.

Findings (all minor, none a defect):

- src/ui/profiles.rs (~l.197-215, ~l.262-268) — `self.profile.kind == Kind::Elastic && self.api_key` is repeated three times (user field, password label, save) — a small `fn is_api_key(&self) -> bool` removes the repeat.
- src/ui/profiles.rs (~l.298) — second `impl ProfileForm` block directly after the first; merge into the existing impl.
- src/store/profiles.rs `Auth::parse` — `if label == Auth::None.label()` compares against the label of a variant; `match label { "none" => Auth::None, _ => Auth::Password }` is the idiomatic form and keeps the string in one place with `label()`.
- src/ui/profiles.rs — API key choice, `auth_picked` and host-based auth guessing go beyond the card's scope (None vs Password); not a guideline defect, but extra state (`api_key`, `auth_picked`) for the overseer to confirm is wanted.

VERDICT: accept

KANBAN-DONE Y-01
