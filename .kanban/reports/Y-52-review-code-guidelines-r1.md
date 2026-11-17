# Y-52 review — code-guidelines, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean (2012 passed).

- `TabOwner<'a>` borrows `&str` folder/name; no `String` clone per tab per frame. `group_of`/`of_group`/`tab_in` lifetimes are right.
- Profile lookup via `Bar::by_id` (`HashMap<i64, usize>`), rebuilt on `count`/`revision` change; `reload_profiles` is the only writer of `profiles` and bumps `profiles_revision`.
- Folder list (`Bar::folders`) is rebuilt only when tabs or profiles change; no per-frame sort.
- No dead code, no `#[allow]`, `match`/`is_none_or`/`filter_map` used idiomatically.

Findings (minor, not defects):

- src/ui/tabs.rs:~2357 — the blank line between `drawn` and the `dots` doc comment was deleted — fmt does not flag it, but the diff carries unrelated churn; restore it.
- src/ui/tabs.rs `Bar.count` — `revision` already changes on every `self.profiles` write, so `count` is a second guard for the same event; keep only if a profiles write without a bump is expected.
- src/ui/tabs.rs `show_bar` — `owners` is still a per-frame `Vec<Option<TabOwner>>` (one alloc per frame, no `String`s); within the card's scope, noted only.

VERDICT: accept

KANBAN-DONE Y-52
