# S-12 review — architecture r1

Scope: `git diff build...HEAD` = install.sh, install.ps1, README.md only. No other files touched. No Rust, so threading rules n/a.

Checked:
- Archive names/layout in install.sh and install.ps1 match `.github/workflows/release.yml` (`mssql-ui-<tag>-<target>.{tar.gz,zip}`, top dir = name, `mssql-ui.app`, `mssql-ui.desktop`, `mssql-ui.png`, `mssql-ui.exe`).
- Env vars in README match those read in tests/ and examples/ (MSSQL/REDIS/ES_TEST_*, PERF_*).
- Dry run of install.sh (macOS aarch64, file:// MSSQL_UI_BASE_URL, temp HOME): fetch, download, "Checksum verified", quarantine message, installed `$HOME/Applications/mssql-ui.app`. Works. Linux branch not run on this host.
- shellcheck not installed here; not run.

Findings (minor, none blocking):
- install.sh:57 — "Removed the quarantine attribute" is printed even when `xattr` failed (`|| true`). Statement may be false; low impact.
- install.ps1:38 — `-ne` is already case-insensitive in PowerShell; the second `-and` comparison is redundant. Simplify to `$actual -ne $entry.Hash`.
- install.sh:54-55 — macOS unzip path assumes the archive's top dir equals the archive name; holds for release.yml, breaks silently if packaging changes. Acceptable coupling, noted.

VERDICT: accept

KANBAN-DONE S-12
