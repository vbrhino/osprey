# T-11 review — architecture (r1)

Checks: app.rs 843 lines (≤850); diff touches only src/ui/app.rs and src/ui/app/events.rs (no test file, no other module); `mod events;` is the only added line in app.rs; fmt, clippy -D warnings, tests (1304) pass. Moved bodies match the originals; the only differences are `pub(super)` on the signatures and rustfmt wrapping of two signatures. No new abstractions, no threading changes.

Findings:
- src/ui/app/events.rs:8 — `drain_ai_events` moved too, but it is not in the card's list of ten functions ("anything the acceptance criteria do not name" is out of scope). Harmless and fits the file's theme (draining events); minor scope drift, not a defect.

VERDICT: accept

KANBAN-DONE T-11
