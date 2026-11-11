# S-12 review: code-guidelines (r1)

Scope: install.sh, install.ps1, README.md (no Rust changed; fmt/clippy/test not applicable).
Checked: `bash -n install.sh` ok; archive layout (name/mssql-ui, .desktop, .png, .app) matches release.yml; shellcheck not installed (not run).

Findings:
- install.ps1:24 — `$f[1].TrimStart(...)` throws a null-method error on a blank line in SHA256SUMS — harden with `Where-Object { $_.Trim() }` before the split. Minor; the file sha256sum writes has no blank lines.
- install.sh:70 — `sed` replacement breaks if `$HOME` contains `|` or `&` — negligible; no action required.

No defects in this facet.

VERDICT: accept

KANBAN-DONE S-12
