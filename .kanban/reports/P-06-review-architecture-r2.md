# P-06 review — architecture (r2)

Delta `c3bd28b..a28b50e`; full card `git diff build...HEAD` still touches only `src/db/worker.rs` and
`tests/live.rs`. No public signature changed; `Refused`, `tokenize`, `TokenKind` are existing public
items, used, not altered. Threading unchanged. `cargo fmt --check`, `cargo clippy --all-targets -D
warnings` clean; `cargo test --lib` 307 passed.

r1 findings:
1. Ungated estimated path — fixed. `check_estimated_script` (`src/db/worker.rs:354`) refuses, before
   anything is sent, any script with a word/quoted ident starting `SHOWPLAN`, and any script that does not
   tokenize; message carries the gate's `read-only connection:` prefix. Fail-closed like the gate; the
   false positive (an object named `showplan…`) is the acceptable side. Unit + live test added.
2. Plan sets on plain `Execute` — fixed: collected only when `plans.collects()` (`:755`).
3. No `Plan` without plan rows — documented at the send (`:672`); handed to P-21 in implement-r2.

No new findings. `Plans::collects`/`runs` stay private two-liners; no over-engineering.

VERDICT: accept

KANBAN-DONE P-06
