# R-11 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings, tests green (902 passed); `grep -rn is_kv src` empty.

Findings:
- src/ui/conn_tree.rs:188 — tree choice (KeyTree vs Explorer) asks `caps().catalog`. Catalog is "lists objects for completion/search", not "which tree renders". Elasticsearch (catalog false) would render the KeyTree instead of its IndexTree. architecture.md says engine-specific UI/commands are chosen by matching the engine (Backend/Kind), not by a cap. Match on `link.kind()` (exhaustive) instead. Also outside the card's named scope (`link.rs`, `ui/app/**`) but required by the empty-grep criterion; the match is the right form.
- src/ui/app/run.rs:338, src/ui/app/connection.rs:241 — `Kind::Redis => kv, _ => sql` wildcard sends the SQL `Command` for every other kind (incl. `Elastic`). Defeats the stated goal that a new variant makes the compiler list each place, and the card's "a third engine never falls into the SQL Server branches". Criterion says engine-specific sends match on `Backend` in `ui/link.rs`; here the match lives in `app/` on `Kind` with a catch-all. Spell out `Kind::Mssql`/`Kind::Redis` arms (and `Kind::Elastic` arm failing the tab per architecture.md), or move the send into a `Link` method matching `Backend`.
- src/ui/app/connection.rs:100 — `App::kind` is moved and its source changed (`link.profile.kind` → `link.kind()` via backend). Equivalent today; fine. But `Link::kind()` hard-codes `Sql→Mssql`, so a second SQL-ish backend or Elastic backend needs a new `Backend` variant anyway — OK, no action; noted only so R-12/R-18 extend this match rather than add a parallel one.
- src/ui/app/connection.rs:108 — `tab_caps` falls back to the bound profile's kind when the link is closed, not "Mssql caps when no link" as the criterion literally reads. Needed to keep Redis closed-tab behaviour unchanged (old `tab_is_kv` did the same). Correct; criterion wording is looser than the code. No action.
- src/ui/app/ai.rs:26 — `NO_AI_FOR_REDIS` / `NO_PLAN_FOR_REDIS` still name Redis while the guard is now cap-based; message is wrong for a future engine. Out of scope (new behaviour); park for R-18.

VERDICT: rework

KANBAN-DONE R-11
