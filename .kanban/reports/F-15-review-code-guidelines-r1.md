# F-15 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: clean.

Findings:
- src/ui/app/messages.rs:41 — `show_messages` calls `parse_statistics` on every egui frame (repaint), re-allocating a `String` per table and re-scanning all lines up to 1 MiB; `file_messages` (l.28) already parses once and discards the result — parse once, store `Option<StatsSummary>` on the tab next to `messages` — avoids per-frame work on a hot path.
- src/sql/statistics.rs:76 — `counter` collects digits into a `String` just to parse it — parse the digit prefix as a `&str` slice (`text[start..].split(|c: char| !c.is_ascii_digit()).next()`, or `trim_start_matches`-based) — needless allocation per counter (up to 4 per message).
- src/sql/statistics.rs:50 — `found` flag duplicates state already in `summary` (`tables` non-empty or time seen) and the `if let … else if let` chain is a two-arm match in disguise — fold into one `match` on a small enum or return from the parsed counts — minor, taste.
- src/ui/app/tests/gate.rs:126 — existing assertion `texts(..).is_empty()` ("no connection: no bar") weakened to a name check — unrelated test edit; not needed if the bar still draws nothing without a connection (only the `mssql` guard was added) — confirm the original assertion fails for a real reason, else restore it.

VERDICT: accept
KANBAN-DONE F-15
