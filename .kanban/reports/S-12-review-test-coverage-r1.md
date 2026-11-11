# S-12 review — test-coverage r1

Diff: README.md, install.sh, install.ps1 only. No test files, no test script committed.

## Findings

1. install.sh (whole file) — no repeatable test. AC4 dry run exists only as a transcript in `S-12-implement-r1.md`; nothing in the repo fails if the script regresses (checksum skipped, wrong dest, Exec not rewritten). Minor: card scope is the 3 files, so a committed test script was not required.
2. install.sh:53-68 — Linux/WSL branch was not executed by the implementer. I ran it with a stub `uname` on PATH, temp HOME, `file://` base URL: exit 0, installs `~/.local/bin/mssql-ui` (755), icon under hicolor, `.desktop` Exec rewritten to the absolute path, PATH note printed. Behaviour is correct; the evidence is mine, not the card's.
3. install.sh:25-27 — "SHA256SUMS lists no archive for target" path checked by me (dies, rc 1). Checksum-mismatch and missing-`MSSQL_UI_REPO` paths were checked by the implementer. Unsupported-platform die (line 21) not run by anyone.
4. install.ps1 (whole file) — never executed (no pwsh here). Checksum compare, `-like` name match, shortcut creation unverified. Acceptance "checksum verified" for Windows has no evidence beyond reading the code.
5. install.sh — `shellcheck` not installed; AC says "clean if installed", so acceptable, but unverified.
6. README.md:85 — env var table checked: `MSSQL_TEST_HOST/PORT/PASSWORD` exist in tests. Other engines' vars and `PERF_*` not re-verified by me.

## Notes
- No test in the diff exists to be judged for uselessness.
- Real defects in this facet: none found; gaps are missing durable tests and unrun ps1.

VERDICT: accept

KANBAN-DONE S-12
