# P-23 review — code-guidelines (r1)

Checked: `git diff build...HEAD` (src/ui/tabs.rs only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]`, no dead code.

Findings (minor, taste, not blocking):
- src/ui/tabs.rs:`default_title` — `format!("{QUERY} {number}")` allocates twice per loop iteration (once in the `any` closure per tab). Cold path; build the candidate once per number if you care.
- src/ui/tabs.rs:`show_bar` — `titled = Some(self.draft.clone())` could be `std::mem::take(&mut self.draft)`; saves one clone on a once-per-rename path.

VERDICT: accept

KANBAN-DONE P-23
