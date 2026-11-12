# V-02 review — code-guidelines (round 2)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all pass. Fix commit: e268b17.

## Round-1 findings
1. `.bak` file — fixed (no tracked `.bak`).
2. Bool flags — fixed (`BarAction` enum, `match chosen`). No new defect.
3. `paused_rows(&mut self)` — not fixed (`paused.rs:92`); still works, taste-level, not a defect.
4. Duplicate "follows" check — fixed (`follows` helper, used by `run_paused` and `pause_of`).
5. Inline `BTreeMap` — fixed (imported in `app.rs:3`).
6. Blank line in `run.rs` — fixed.
7. `format_count` allocation — left as is; low priority, accepted.

No new defects in the changed code.

VERDICT: accept
KANBAN-DONE V-02
