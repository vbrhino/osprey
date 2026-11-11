# Q-14 review — architecture (r1)

Checked: `git diff build...HEAD` (6 files), `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` (693 passed). Signatures in architecture.md §ui/tabs.rs match (`start` -> bool as the card says). No new traits, generics, Cargo or lib/mod changes.

Findings:

- src/ui/app/run.rs:178-225 — `send_run`/`explain` gain a refusal path (`TAB_OF_ANOTHER_CONNECTION`, status save/restore) — the card scope is "elsewhere only the compile fix"; app routing is Q-15. It is the minimal way to honour the new `bool`, but the user-visible string and the `session.status` restore are Q-15 behaviour landed early. Q-15 should own/replace it; no rework needed.
- src/ui/app.rs:438 — `tab_profile_id()` maps "no profile id" to the sentinel `0` — an app connected without a stored profile (tests only today) uses profile 0, and `Tabs::start` never binds an unbound tab (`profile_id: None`) to the profile it runs under. Harmless now, throwaway when Q-15 routes by real id; keep it from spreading.
- src/ui/tabs.rs:~255 (`start`) — starting a second tab for a profile that already runs one drops the first entry from `running` but leaves that tab at `Status::Running` with no spinner and no way to finish. The app guards it (`ANOTHER_RUNNING`), so unreachable today; a `Tabs`-level invariant would be safer (refuse or finish the old one). Not a defect in this card's criteria.
- src/ui/tabs.rs:141-146 (`close` of the only tab) — the replacement tab is `profile_id: None`; the binding is lost. Consistent with "no connection" semantics; note for Q-15 if a closed lone tab should stay on its connection.

No defects against the acceptance criteria: `add_for`/`saved`/`new` round-trip `profile_id`; per-profile `running`/`finish`/`disconnected` (keeps rows, keeps an own failure); `start` refuses a foreign-bound tab (tested); `open_table`/`open_key` reuse per profile (tested).

VERDICT: accept

KANBAN-DONE Q-14
